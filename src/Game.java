package com.alexgorbatchev.clickclack;

import static java.lang.Math.*;

import android.app.*;
import android.content.*;
import android.content.res.Configuration;
import android.graphics.*;
import android.media.*;
import android.os.*;
import android.text.SpannableString;
import android.text.Spanned;
import android.text.style.LeadingMarginSpan;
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

  private native void playback(boolean active, boolean resting, boolean outlines);

  private native void touch(int action, int id, float x, float y);

  private native void checkUpdates();

  private native void continueUpdate();

  private native void cancelUpdate();

  private static boolean started;
  private boolean ready, resumed;
  private final Runnable timeout = this::refresh;
  Board view;
  SharedPreferences prefs;
  SoundPool pool;
  final HashMap<String, Integer> sounds = new HashMap<>();
  boolean audio, vibration, outlines;
  int minutes;
  long deadline;
  AlertDialog dialog;
  UpdateDialog updates;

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
    outlines = prefs.getBoolean("outlines", false);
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
    if (updates != null) updates.dismiss();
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
    playback(active, asleep, outlines);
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

  private CheckBox toggle(LinearLayout panel, String label, boolean checked, int height) {
    CheckBox option = new CheckBox(this);
    option.setText(label);
    option.setChecked(checked);
    option.setMinHeight(height);
    panel.addView(option);
    return option;
  }

  void settings() {
    LinearLayout panel = new LinearLayout(this);
    panel.setOrientation(LinearLayout.VERTICAL);
    int p = (int) (24 * getResources().getDisplayMetrics().density);
    panel.setPadding(p, p / 2, p, p / 2);
    CheckBox sound = toggle(panel, "Sounds", audio, 2 * p);
    CheckBox touch = toggle(panel, "Haptic clicks", vibration, 2 * p);
    CheckBox edges = toggle(panel, "Object outlines", outlines, 2 * p);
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
    panel.addView(versionRow(p));
    dialog =
        new AlertDialog.Builder(this)
            .setTitle("Grown-ups")
            .setNeutralButton("Exit game", (d, w) -> finish())
            .setNegativeButton("Cancel", null)
            .setPositiveButton(
                "Start play",
                (d, w) -> {
                  audio = sound.isChecked();
                  vibration = touch.isChecked();
                  outlines = edges.isChecked();
                  minutes = times.getCheckedRadioButtonId() - 100;
                  deadline = System.currentTimeMillis() + minutes * 60000L;
                  prefs
                      .edit()
                      .putBoolean("audio", audio)
                      .putBoolean("vibration", vibration)
                      .putBoolean("outlines", outlines)
                      .putInt("minutes", minutes)
                      .putLong("deadline", deadline)
                      .apply();
                  refresh();
                })
            .create();
    ScrollView scroll = new DialogBody(dialog);
    scroll.addView(panel);
    dialog.setView(scroll);
    dialog.show();
  }

  LinearLayout versionRow(int padding) {
    TextView number = new TextView(this);
    try {
      number.setText(
          "Version " + getPackageManager().getPackageInfo(getPackageName(), 0).versionName);
    } catch (android.content.pm.PackageManager.NameNotFoundException e) {
      number.setText("Click Clack");
    }
    Button check = new Button(this, null, android.R.attr.buttonBarButtonStyle);
    check.setText("Check for updates");
    check.setOnClickListener(
        v -> {
          showUpdateDialog();
          checkUpdates();
        });
    LinearLayout version =
        new LinearLayout(this) {
          @Override
          protected void onMeasure(int width, int height) {
            number.measure(0, 0);
            check.measure(0, 0);
            int needed = number.getMeasuredWidth() + check.getMeasuredWidth() + padding / 2;
            setOrientation(needed <= MeasureSpec.getSize(width) ? HORIZONTAL : VERTICAL);
            super.onMeasure(width, height);
          }
        };
    version.setGravity(Gravity.CENTER_VERTICAL);
    version.setPadding(0, padding / 2, 0, 0);
    version.addView(
        number,
        new LinearLayout.LayoutParams(
            ViewGroup.LayoutParams.WRAP_CONTENT, ViewGroup.LayoutParams.WRAP_CONTENT, 1));
    version.addView(check);
    return version;
  }

  // AlertDialog reserves only the first action's height when Android stacks its
  // buttons. Give the rest of the footer room before measuring the scrolling body.
  static final class DialogBody extends ScrollView {
    private final AlertDialog owner;

    DialogBody(AlertDialog owner) {
      super(owner.getContext());
      this.owner = owner;
    }

    @Override
    protected void onMeasure(int width, int height) {
      ViewParent parent = owner.getButton(AlertDialog.BUTTON_NEGATIVE).getParent();
      if (parent instanceof LinearLayout
          && ((LinearLayout) parent).getOrientation() == LinearLayout.VERTICAL
          && MeasureSpec.getMode(height) == MeasureSpec.AT_MOST) {
        View footer = (View) parent;
        int extra = Math.max(0, footer.getMeasuredHeight() - footer.getMinimumHeight());
        height =
            MeasureSpec.makeMeasureSpec(
                Math.max(0, MeasureSpec.getSize(height) - extra), MeasureSpec.AT_MOST);
      }
      super.onMeasure(width, height);
    }
  }

  void showUpdateDialog() {
    updates = new UpdateDialog();
    updates.show();
  }

  // Keep the parent's unsaved settings and the timer intact behind the update.
  final class UpdateDialog extends AlertDialog {
    final TextView message = new TextView(getContext());
    final ScrollView scroll = new DialogBody(this);
    final ProgressBar progress =
        new ProgressBar(getContext(), null, android.R.attr.progressBarStyleHorizontal);

    UpdateDialog() {
      super(Game.this);
      setTitle("Click Clack");
      int p = (int) (24 * getResources().getDisplayMetrics().density);
      LinearLayout body = new LinearLayout(getContext());
      body.setOrientation(LinearLayout.VERTICAL);
      body.setPadding(p, p / 2, p, p / 2);
      message.setTextSize(16);
      message.setLineSpacing(p / 12f, 1);
      message.setText("Checking for updates…");
      message.setAccessibilityLiveRegion(View.ACCESSIBILITY_LIVE_REGION_POLITE);
      body.addView(message);
      progress.setVisibility(View.GONE);
      body.addView(progress);
      scroll.addView(body);
      setView(scroll);
      setButton(BUTTON_NEGATIVE, "Close", (d, w) -> cancel());
      setButton(BUTTON_POSITIVE, "Update", (DialogInterface.OnClickListener) null);
      setOnCancelListener(d -> cancelUpdate());
      setCanceledOnTouchOutside(false);
    }

    @Override
    protected void onStart() {
      super.onStart();
      Button action = getButton(BUTTON_POSITIVE);
      action.setVisibility(View.GONE);
      // AlertDialog's default listener would dismiss the dialog after each step.
      action.setOnClickListener(v -> continueUpdate());
    }

    // Keep wrapped lines aligned with the list text and the bullets in the margin.
    void showMessage(String text) {
      if (!text.contains("\n• ")) {
        message.setText(text);
        return;
      }
      SpannableString list = new SpannableString(text);
      int indent = (int) Math.ceil(message.getPaint().measureText("• "));
      for (int start = 0; start < text.length(); ) {
        int end = text.indexOf('\n', start);
        if (end == -1) end = text.length();
        if (text.startsWith("• ", start))
          list.setSpan(
              new LeadingMarginSpan.Standard(0, indent),
              start,
              end,
              Spanned.SPAN_EXCLUSIVE_EXCLUSIVE);
        start = end + 1;
      }
      message.setText(list);
    }
  }

  void updateStatus(String title, String text, String action, String dismiss, int percent) {
    runOnUiThread(
        () -> {
          if (updates == null || !updates.isShowing()) return;
          updates.setTitle(title);
          updates.showMessage(text);
          updates.scroll.scrollTo(0, 0);
          updates.progress.setVisibility(percent < 0 ? View.GONE : View.VISIBLE);
          if (percent >= 0) updates.progress.setProgress(percent);
          Button button = updates.getButton(AlertDialog.BUTTON_POSITIVE);
          button.setText(action);
          button.setVisibility(action.isEmpty() ? View.GONE : View.VISIBLE);
          updates.getButton(AlertDialog.BUTTON_NEGATIVE).setText(dismiss);
        });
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
