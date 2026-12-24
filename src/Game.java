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
import java.util.HashMap;
import java.util.List;

public class Game extends Activity {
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
  protected void onPause() {
    view.cancel();
    view.removeCallbacks(view.timeout);
    pool.autoPause();
    super.onPause();
  }

  @Override
  protected void onDestroy() {
    if (dialog != null) dialog.dismiss();
    view.art.pieces.stopLoading();
    pool.release();
    super.onDestroy();
  }

  @Override
  public void onWindowFocusChanged(boolean focus) {
    super.onWindowFocusChanged(focus);
    if (!focus) {
      view.cancel();
      view.removeCallbacks(view.timeout);
      return;
    }
    getWindow()
        .getDecorView()
        .setSystemUiVisibility(
            View.SYSTEM_UI_FLAG_IMMERSIVE_STICKY
                | View.SYSTEM_UI_FLAG_FULLSCREEN
                | View.SYSTEM_UI_FLAG_HIDE_NAVIGATION
                | View.SYSTEM_UI_FLAG_LAYOUT_STABLE
                | View.SYSTEM_UI_FLAG_LAYOUT_HIDE_NAVIGATION
                | View.SYSTEM_UI_FLAG_LAYOUT_FULLSCREEN);
    view.armTimer();
    view.last = 0;
    view.invalidate();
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
                  view.armTimer();
                  view.invalidate();
                })
            .show();
  }

  // Large, nearly square screens such as an open foldable.
  static boolean roomy(int width, int height, float density) {
    int shorter = min(width, height);
    return shorter >= 600 * density && 4 * shorter >= 3 * max(width, height);
  }

  @Override
  public void onConfigurationChanged(Configuration config) {
    super.onConfigurationChanged(config);
    view.arrange(view.getWidth(), view.getHeight());
  }

  final class Board extends View {
    final Door door = new Door(this::play);
    final Railway rail = new Railway(this::play);
    final Marbles marbles = new Marbles(this::play);
    final Switchboard switches = new Switchboard(this::play);
    final Lift lift = new Lift(this::play);
    final Latches latches = new Latches(this::play);
    final Rocket rocket = new Rocket(this::clatter);
    final Wall wall = new Wall(this::clatter);
    final Mechanisms[] toys = {door, rail, marbles, switches, lift, latches, rocket, wall};
    final Painter art = new Painter(getResources(), toys);
    final Pane[] panes = {new Pane(), new Pane()};
    int focus;
    boolean dual;
    float scale, top, panelWidth;
    final float[] corner = new float[2];
    final Shelf[] shelves = {new Shelf(), new Shelf()};
    int upperInset, lowerInset, sideInset;
    long last, hold;

    Board() {
      super(Game.this);
      setKeepScreenOn(true);
      focus = prefs.getInt("focus", 0);
      panes[focus].toy = prefs.getInt("board", 0);
      panes[1 - focus].toy = prefs.getInt("other", (panes[focus].toy + 1) % toys.length);
    }

    final Runnable timeout =
        () -> {
          cancel();
          armTimer();
        };

    void armTimer() {
      removeCallbacks(timeout);
      if (minutes > 0 && !resting())
        postDelayed(timeout, max(1, deadline - System.currentTimeMillis()));
    }

    // Toys that keep going by themselves only buzz while they are touched.
    void clatter(String name) {
      if (panes[0].pointer >= 0 || panes[1].pointer >= 0) play(name);
      else sound(name);
    }

    private void sound(String name) {
      if (!hasWindowFocus() || resting()) return;
      Integer id = sounds.get(name);
      if (audio && id != null) pool.play(id, .65f, .65f, 1, 0, 1);
    }

    void play(String name) {
      if (!hasWindowFocus() || resting()) return;
      sound(name);
      if (vibration
          && !name.equals("tap")
          && !name.equals("roll")
          && !name.equals("chuff")
          && !name.equals("rumble"))
        performHapticFeedback(
            name.equals("ratchet")
                ? HapticFeedbackConstants.CLOCK_TICK
                : HapticFeedbackConstants.KEYBOARD_TAP);
    }

    @Override
    public WindowInsets onApplyWindowInsets(WindowInsets insets) {
      if (Build.VERSION.SDK_INT >= 28) {
        DisplayCutout cutout = insets.getDisplayCutout();
        int upper = cutout == null ? 0 : cutout.getSafeInsetTop();
        int lower = cutout == null ? 0 : cutout.getSafeInsetBottom();
        int side = cutout == null ? 0 : max(cutout.getSafeInsetLeft(), cutout.getSafeInsetRight());
        if (upper != upperInset || lower != lowerInset || side != sideInset) {
          upperInset = upper;
          lowerInset = lower;
          sideInset = side;
          arrange(getWidth(), getHeight());
        }
      }
      return super.onApplyWindowInsets(insets);
    }

    @Override
    protected void onSizeChanged(int w, int h, int oldW, int oldH) {
      arrange(w, h);
      // A drag that starts at the edge of the screen belongs to the toy, not to Android.
      if (Build.VERSION.SDK_INT >= 29)
        setSystemGestureExclusionRects(List.of(new Rect(0, 0, w, h)));
    }

    void arrange(int w, int h) {
      if (w <= 0 || h <= upperInset + lowerInset) return;
      cancel();
      // Two toys fit side by side on an open foldable or a phone lying on its side.
      dual = roomy(w, h, getResources().getDisplayMetrics().density) || 2 * w >= 3 * h;
      panelWidth = dual ? w * .5f : w;
      // The camera can sit in the wooden rim, clear of the controls. Keep the two
      // outer margins equal when the device is turned sideways.
      float width = panelWidth - (dual ? sideInset : 2 * sideInset), height = h - lowerInset;
      float upright = min(width / 410, min(height / 842, (height - upperInset) / 818));
      float sideways = min(width / 640, (height - upperInset) / 684);
      if (sideways > upright) {
        // The buttons go to the outer edges, under the thumbs, and the toys to the middle.
        scale = sideways;
        top = upperInset + (height - upperInset - 676 * scale) / 2;
        float room = width / scale - 420;
        for (int i = 0; i < 2; i++) {
          boolean before = dual && i == 0;
          corner[i] =
              before ? panelWidth - 410 * scale : (dual ? panelWidth : sideInset) + 10 * scale;
          shelves[i].beside(before ? -room / 2 : 400 + room / 2, min(126, room / 2));
        }
      } else {
        scale = upright;
        float extra = height / scale - 842;
        top = max(upperInset - 24 * scale, scale * (4 + extra * .25f));
        float room = (height - top) / scale - 676, step = max(76, min(92, (room - 6) / 2));
        for (int i = 0; i < 2; i++) {
          float edge = dual ? (i == 0 ? sideInset : panelWidth) : sideInset;
          corner[i] = edge + (width - 400 * scale) / 2;
          shelves[i].below(676 + room / 2, step);
        }
      }
    }

    // On a single screen both toys share the one place.
    float origin(int side) {
      return corner[dual ? side : 1];
    }

    Shelf shelf(int side) {
      return shelves[dual ? side : 1];
    }

    @Override
    protected void onDraw(Canvas canvas) {
      long now = SystemClock.uptimeMillis();
      boolean asleep = resting(), playing = !asleep && hasWindowFocus();
      if (getKeepScreenOn() == asleep) setKeepScreenOn(!asleep);
      float dt = last == 0 ? 0 : min(.08f, (now - last) * .001f);
      float progress = hold == 0 ? 0 : (now - hold) / 1800f;
      boolean animate = hold != 0;
      art.background(canvas, getWidth(), getHeight(), dual, asleep);
      art.pieces.scale = scale;
      int count = dual ? 2 : 1;
      for (int i = 0; i < count; i++) {
        Pane pane = panes[dual ? i : focus];
        if (playing) {
          Mechanisms m = toys[pane.toy];
          m.step(dt);
          animate |= m.moving();
        }
        canvas.save();
        canvas.translate(i * panelWidth, 0);
        canvas.clipRect(0, 0, panelWidth, getHeight());
        canvas.translate(origin(i) - i * panelWidth, top);
        canvas.scale(scale, scale);
        art.draw(pane.toy, shelf(i), i == count - 1, asleep, progress);
        canvas.restore();
      }
      // Start after the first board has drawn, leaving startup free to load its own parts.
      if (playing) art.prepare();
      if (progress >= 1) {
        cancel();
        settings();
        return;
      }
      last = animate ? now : 0;
      if (animate && hasWindowFocus()) postInvalidateOnAnimation();
    }

    void cancel() {
      for (Pane pane : panes) pane.finish(true);
      last = hold = 0;
      invalidate();
    }

    void select(int side, int toy) {
      Pane current = panes[side], other = panes[1 - side];
      if (current.toy == toy && focus == side) return;
      if (toy == other.toy) {
        other.finish(true);
        other.toy = current.toy;
      }
      current.toy = toy;
      focus = side;
      prefs.edit().putInt("focus", focus).putInt("board", toy).putInt("other", other.toy).apply();
    }

    @Override
    public boolean onTouchEvent(MotionEvent event) {
      int action = event.getActionMasked(), index = event.getActionIndex();
      if (action == MotionEvent.ACTION_CANCEL) {
        cancel();
        return true;
      }
      if (action == MotionEvent.ACTION_DOWN || action == MotionEvent.ACTION_POINTER_DOWN) {
        int side = dual ? (event.getX(index) < panelWidth ? 0 : 1) : focus;
        Pane pane = panes[side];
        if (pane.pointer == -1) pane.begin(side, event, index);
      } else {
        for (Pane pane : panes) {
          if (pane.pointer < 0) continue;
          int i = event.findPointerIndex(pane.pointer);
          if (i == -1) continue;
          if (action == MotionEvent.ACTION_MOVE) pane.move(event, i);
          if ((action == MotionEvent.ACTION_POINTER_UP || action == MotionEvent.ACTION_UP)
              && i == index) {
            pane.move(event, i);
            pane.finish(resting());
          }
        }
      }
      invalidate();
      return true;
    }

    final class Pane {
      int toy, pointer = -1;
      float origin, startX, startY;
      boolean grabbed, parent;

      void begin(int side, MotionEvent event, int index) {
        origin = origin(side);
        float x = (event.getX(index) - origin) / scale, y = (event.getY(index) - top) / scale;
        int slot = shelf(side).at(x, y);
        boolean board = x >= 0 && x <= 400 && y >= 0 && y <= 676;
        if (!board && slot == -1) return;
        pointer = event.getPointerId(index);
        if (board) {
          if (resting()) return;
          select(side, toy);
          grabbed = true;
          toys[toy].down(x, y);
        } else if (slot == toys.length) {
          if (dual && side == 0) return;
          hold = SystemClock.uptimeMillis();
          parent = true;
          startX = x;
          startY = y;
        } else if (!resting()) {
          select(side, slot);
          play("click");
        }
      }

      void move(MotionEvent event, int index) {
        float x = (event.getX(index) - origin) / scale, y = (event.getY(index) - top) / scale;
        if (parent && hypot(x - startX, y - startY) > 48) hold = 0;
        if (grabbed && !resting()) toys[toy].move(x, y);
      }

      void finish(boolean cancel) {
        if (grabbed) toys[toy].up(cancel);
        if (parent) hold = 0;
        grabbed = parent = false;
        pointer = -1;
      }
    }
  }
}
