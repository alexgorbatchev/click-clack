package com.alexgorbatchev.clickclack;

import static java.lang.Math.*;

import android.app.*;
import android.content.*;
import android.content.res.Configuration;
import android.graphics.*;
import android.media.*;
import android.os.*;
import android.view.*;
import android.widget.*;
import android.window.OnBackInvokedDispatcher;
import java.io.*;
import java.util.Collections;
import java.util.HashMap;

public class Game extends Activity {
  private native boolean startHost(int focus, int board, int other, boolean gl);

  private native void surface(Surface surface, float density, boolean attached);

  private native void resize(int w, int h, float density, int top, int bottom, int side);

  private native void lifecycle(int state);

  private native void configuration(int mode);

  private native void playback(boolean active, boolean resting);

  private native void touch(int action, int id, float x, float y);

  private static boolean started;
  private boolean ready, resumed;
  private final Runnable timeout = this::refresh;
  Board view;
  SharedPreferences prefs;
  SoundPool pool;
  final HashMap<String, Integer> sounds = new HashMap<>();
  boolean audio, vibration;
  int minutes;
  long deadline;
  AlertDialog dialog;

  @Override
  public void onCreate(Bundle state) {
    super.onCreate(state);
    System.loadLibrary("click_clack");
    if (Build.VERSION.SDK_INT >= 28) {
      WindowManager.LayoutParams params = getWindow().getAttributes();
      params.layoutInDisplayCutoutMode =
          Build.VERSION.SDK_INT >= 30
              ? WindowManager.LayoutParams.LAYOUT_IN_DISPLAY_CUTOUT_MODE_ALWAYS
              : WindowManager.LayoutParams.LAYOUT_IN_DISPLAY_CUTOUT_MODE_SHORT_EDGES;
      getWindow().setAttributes(params);
    }
    prefs = getSharedPreferences("play", MODE_PRIVATE);
    audio = prefs.getBoolean("audio", true);
    vibration = prefs.getBoolean("vibration", true);
    minutes = prefs.getInt("minutes", 0);
    deadline = prefs.getLong("deadline", 0);
    pool =
        new SoundPool.Builder()
            .setMaxStreams(10)
            .setAudioAttributes(
                new AudioAttributes.Builder()
                    .setUsage(AudioAttributes.USAGE_GAME)
                    .setContentType(AudioAttributes.CONTENT_TYPE_SONIFICATION)
                    .build())
            .build();
    try {
      for (String name : getAssets().list("")) {
        if (name.endsWith(".wav"))
          try (android.content.res.AssetFileDescriptor fd = getAssets().openFd(name)) {
            sounds.put(name.replace(".wav", ""), pool.load(fd, 1));
          }
      }
    } catch (IOException e) {
      android.util.Log.w("ClickClack", "Audio unavailable", e);
    }
    int board = prefs.getInt("board", 0);
    // A driver crash during the first draw must not strand the player in a launch loop.
    boolean gl = prefs.getBoolean("gl", false) || prefs.getBoolean("starting", false);
    if (!started) {
      prefs.edit().putBoolean("starting", true).commit();
      started = true;
    }
    ready = startHost(prefs.getInt("focus", 0), board, prefs.getInt("other", (board + 1) % 8), gl);
    if (!ready) {
      gpuStatus(2);
      return;
    }
    view = new Board();
    setContentView(view);
    setVolumeControlStream(AudioManager.STREAM_MUSIC);
    if (Build.VERSION.SDK_INT >= 33) {
      getOnBackInvokedDispatcher()
          .registerOnBackInvokedCallback(
              OnBackInvokedDispatcher.PRIORITY_DEFAULT, this::onBackPressed);
    }
  }

  // Small hands go back by accident. The grown-ups' panel has the way out.
  @Override
  public void onBackPressed() {}

  @Override
  protected void onResume() {
    super.onResume();
    if (!ready) return;
    resumed = true;
    lifecycle(1);
    refresh();
  }

  @Override
  protected void onPause() {
    if (ready) {
      resumed = false;
      refresh();
      lifecycle(0);
      pool.autoPause();
    }
    super.onPause();
  }

  @Override
  protected void onDestroy() {
    if (dialog != null) dialog.dismiss();
    if (ready && isFinishing()) lifecycle(-1);
    pool.release();
    super.onDestroy();
  }

  @Override
  public void onConfigurationChanged(Configuration config) {
    super.onConfigurationChanged(config);
    if (ready) {
      configuration(config.uiMode);
      view.arrange();
    }
  }

  @Override
  public void onWindowFocusChanged(boolean focus) {
    super.onWindowFocusChanged(focus);
    if (!ready) return;
    if (focus) {
      getWindow()
          .getDecorView()
          .setSystemUiVisibility(
              View.SYSTEM_UI_FLAG_IMMERSIVE_STICKY
                  | View.SYSTEM_UI_FLAG_FULLSCREEN
                  | View.SYSTEM_UI_FLAG_HIDE_NAVIGATION
                  | View.SYSTEM_UI_FLAG_LAYOUT_STABLE
                  | View.SYSTEM_UI_FLAG_LAYOUT_HIDE_NAVIGATION
                  | View.SYSTEM_UI_FLAG_LAYOUT_FULLSCREEN);
    }
    refresh();
  }

  // The deadline uses wall time so the clock still runs while the app is away.
  void refresh() {
    view.removeCallbacks(timeout);
    boolean active = resumed && hasWindowFocus();
    boolean asleep = resting();
    view.setKeepScreenOn(!asleep);
    playback(active, asleep);
    if (active && minutes > 0 && !asleep)
      view.postDelayed(timeout, max(1, deadline - System.currentTimeMillis()));
  }

  // Delivered in order from the native feedback worker.
  void remember(int focus, int board, int other) {
    prefs.edit().putInt("focus", focus).putInt("board", board).putInt("other", other).apply();
  }

  void gpuStatus(int status) {
    if (status == 2) {
      prefs.edit().remove("starting").remove("gl").apply();
      runOnUiThread(
          () -> {
            if (isFinishing() || isDestroyed()) return;
            new AlertDialog.Builder(this)
                .setTitle("Click Clack")
                .setMessage(
                    "This device could not start the 3D renderer. Close the game and try again.")
                .setPositiveButton("Close", (d, w) -> finish())
                .setCancelable(false)
                .show();
          });
    } else if (status == 1) {
      prefs.edit().putBoolean("gl", true).apply();
    }
  }

  void firstFrame() {
    if (prefs.contains("starting")) prefs.edit().remove("starting").apply();
    // GPUI requests 120 Hz whenever a native window is attached. Prefer 60 Hz for play.
    if (Build.VERSION.SDK_INT >= 30) {
      runOnUiThread(
          () -> {
            if (isDestroyed() || view == null) return;
            Surface surface = view.getHolder().getSurface();
            if (surface.isValid()) {
              surface.setFrameRate(60f, Surface.FRAME_RATE_COMPATIBILITY_DEFAULT);
              android.util.Log.i("ClickClack", "Requested 60 Hz for the game surface");
            }
          });
    }
  }

  void feedback(String name, boolean haptic) {
    runOnUiThread(
        () -> {
          if (!resumed || !hasWindowFocus() || resting()) return;
          Integer id = sounds.get(name);
          if (audio && id != null) pool.play(id, .65f, .65f, 1, 0, 1);
          if (vibration && haptic)
            view.performHapticFeedback(
                name.equals("ratchet")
                    ? HapticFeedbackConstants.CLOCK_TICK
                    : HapticFeedbackConstants.KEYBOARD_TAP);
        });
  }

  void openPanel() {
    runOnUiThread(
        () -> {
          if (resumed && hasWindowFocus() && (dialog == null || !dialog.isShowing())) settings();
        });
  }

  boolean resting() {
    return minutes > 0 && System.currentTimeMillis() >= deadline;
  }

  void settings() {
    LinearLayout panel = new LinearLayout(this);
    panel.setOrientation(LinearLayout.VERTICAL);
    int p = (int) (24 * getResources().getDisplayMetrics().density);
    panel.setPadding(p, p / 2, p, p / 2);
    CheckBox sound = new CheckBox(this), touch = new CheckBox(this);
    sound.setText("Sounds");
    sound.setChecked(audio);
    touch.setText("Haptic clicks");
    touch.setChecked(vibration);
    sound.setMinHeight(2 * p);
    touch.setMinHeight(2 * p);
    panel.addView(sound);
    panel.addView(touch);
    TextView label = new TextView(this);
    label.setText("Play time");
    label.setPadding(0, p / 2, 0, 0);
    panel.addView(label);
    RadioGroup times = new RadioGroup(this);
    for (int value : new int[] {0, 5, 10, 15}) {
      RadioButton option = new RadioButton(this);
      option.setId(value + 100);
      option.setMinHeight(2 * p);
      option.setText(value == 0 ? "Unlimited" : value + " minutes");
      times.addView(option);
    }
    times.check(100 + minutes);
    panel.addView(times);
    ScrollView scroll = new ScrollView(this);
    scroll.addView(panel);
    dialog =
        new AlertDialog.Builder(this)
            .setTitle("Grown-ups")
            .setView(scroll)
            .setNeutralButton("Exit game", (d, w) -> finish())
            .setNegativeButton("Cancel", null)
            .setPositiveButton(
                "Start play",
                (d, w) -> {
                  audio = sound.isChecked();
                  vibration = touch.isChecked();
                  minutes = times.getCheckedRadioButtonId() - 100;
                  deadline = System.currentTimeMillis() + minutes * 60000L;
                  prefs
                      .edit()
                      .putBoolean("audio", audio)
                      .putBoolean("vibration", vibration)
                      .putInt("minutes", minutes)
                      .putLong("deadline", deadline)
                      .apply();
                  refresh();
                })
            .show();
  }

  final class Board extends SurfaceView implements SurfaceHolder.Callback {
    private int top, bottom, side;

    Board() {
      super(Game.this);
      getHolder().addCallback(this);
    }

    void arrange() {
      resize(
          getWidth(), getHeight(), getResources().getDisplayMetrics().density, top, bottom, side);
    }

    @Override
    public void surfaceCreated(SurfaceHolder holder) {
      arrange();
      surface(holder.getSurface(), getResources().getDisplayMetrics().density, true);
    }

    @Override
    public void surfaceChanged(SurfaceHolder holder, int format, int width, int height) {
      surfaceCreated(holder);
    }

    @Override
    public void surfaceDestroyed(SurfaceHolder holder) {
      surface(holder.getSurface(), getResources().getDisplayMetrics().density, false);
    }

    @Override
    public WindowInsets onApplyWindowInsets(WindowInsets insets) {
      if (Build.VERSION.SDK_INT >= 28) {
        DisplayCutout cutout = insets.getDisplayCutout();
        top = cutout == null ? 0 : cutout.getSafeInsetTop();
        bottom = cutout == null ? 0 : cutout.getSafeInsetBottom();
        side = cutout == null ? 0 : max(cutout.getSafeInsetLeft(), cutout.getSafeInsetRight());
        arrange();
      }
      return super.onApplyWindowInsets(insets);
    }

    @Override
    protected void onSizeChanged(int w, int h, int oldW, int oldH) {
      arrange();
      if (Build.VERSION.SDK_INT >= 29)
        setSystemGestureExclusionRects(Collections.singletonList(new Rect(0, 0, w, h)));
    }

    // Preserve all pointer IDs. GPUI's mouse adapter only carries one hand.
    @Override
    public boolean onTouchEvent(MotionEvent event) {
      int kind = event.getActionMasked();
      if (kind == MotionEvent.ACTION_MOVE) {
        for (int i = 0; i < event.getPointerCount(); i++)
          touch(kind, event.getPointerId(i), event.getX(i), event.getY(i));
      } else {
        int i = event.getActionIndex();
        touch(kind, event.getPointerId(i), event.getX(i), event.getY(i));
      }
      return true;
    }
  }
}
