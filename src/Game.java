package com.alexgorbatchev.clickclack;

import static java.lang.Math.*;

import android.app.*;
import android.content.*;
import android.graphics.*;
import android.media.*;
import android.os.*;
import android.view.*;
import android.widget.*;
import java.io.*;
import java.util.HashMap;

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
    prefs = getSharedPreferences("play", MODE_PRIVATE);
    audio = prefs.getBoolean("audio", true);
    vibration = prefs.getBoolean("vibration", true);
    minutes = prefs.getInt("minutes", 0);
    deadline = prefs.getLong("deadline", 0);
    pool =
        new SoundPool.Builder()
            .setMaxStreams(5)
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
  }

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
    dialog =
        new AlertDialog.Builder(this)
            .setTitle("Grown-ups")
            .setView(panel)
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

  final class Board extends View {
    final Mechanisms m = new Mechanisms(this::play);
    final Painter art = new Painter(getResources(), m);
    float scale, left, top, x0, y0, start;
    long last, hold;
    int pointer = -1;
    String control = "";
    boolean moved;

    Board() {
      super(Game.this);
      m.board = prefs.getInt("board", 0);
      setKeepScreenOn(true);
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

    void play(String name) {
      if (!hasWindowFocus() || resting()) return;
      Integer id = sounds.get(name);
      if (audio && id != null) pool.play(id, .65f, .65f, 1, 0, 1);
      if (vibration && !name.equals("roll"))
        performHapticFeedback(HapticFeedbackConstants.KEYBOARD_TAP);
    }

    @Override
    protected void onSizeChanged(int w, int h, int oldW, int oldH) {
      scale = min(w / 400f, h / 780f);
      left = (w - scale * 400) / 2;
      top = (h - scale * 780) / 2;
    }

    @Override
    protected void onDraw(Canvas canvas) {
      long now = SystemClock.uptimeMillis();
      boolean asleep = resting();
      float dt = last == 0 ? 0 : min(.06f, (now - last) / 1000f);
      last = now;
      if (getKeepScreenOn() == asleep) setKeepScreenOn(!asleep);
      if (!asleep && hasWindowFocus()) m.step(dt);
      canvas.drawColor(0xff132d37);
      canvas.translate(left, top);
      canvas.scale(scale, scale);
      float progress = hold == 0 ? 0 : (now - hold) / 1800f;
      art.draw(canvas, asleep, progress);
      if (progress >= 1) {
        cancel();
        settings();
        return;
      }
      if (!hasWindowFocus()) return;
      if (hold > 0
          || (!asleep
              && (m.shake + m.bounce + m.whistle + m.bell + m.dispenser > 0
                  || (m.board == 0 && m.door != (m.opening ? 1 : 0))
                  || (m.board == 1 && m.running)
                  || (m.board == 2 && (abs(m.spin) > 0 || m.gateLift != (m.gate ? 1 : 0)))
                  || (m.board == 2 && !m.balls.isEmpty() && (!m.waiting || m.gate || moving())))))
        postInvalidateOnAnimation();
    }

    boolean moving() {
      for (Mechanisms.Marble b : m.balls) if (b.speed > 0) return true;
      return false;
    }

    void cancel() {
      m.dragging = false;
      pointer = -1;
      hold = 0;
      control = "";
      invalidate();
    }

    @Override
    public boolean onTouchEvent(MotionEvent e) {
      int action = e.getActionMasked(), index = e.getActionIndex();
      if (action == MotionEvent.ACTION_CANCEL) {
        cancel();
        return true;
      }
      if (action == MotionEvent.ACTION_DOWN) {
        pointer = e.getPointerId(0);
        x0 = (e.getX() - left) / scale;
        y0 = (e.getY() - top) / scale;
        moved = false;
        control = press(x0, y0);
      } else if (pointer >= 0 && action == MotionEvent.ACTION_MOVE) {
        int i = e.findPointerIndex(pointer);
        if (i >= 0) drag((e.getX(i) - left) / scale, (e.getY(i) - top) / scale);
      } else if ((action == MotionEvent.ACTION_UP || action == MotionEvent.ACTION_POINTER_UP)
          && e.getPointerId(index) == pointer) {
        drag((e.getX(index) - left) / scale, (e.getY(index) - top) / scale);
        if (!resting()) release();
        cancel();
      }
      invalidate();
      return true;
    }

    String press(float x, float y) {
      if (x < 0 || x > 400 || y < 0 || y > 780) return "";
      if (y >= 685 && x >= 313) {
        hold = SystemClock.uptimeMillis();
        return "parent";
      }
      if (resting()) return "";
      if (y >= 685) {
        m.board = min(2, (int) (x / 104));
        prefs.edit().putInt("board", m.board).apply();
        play("click");
        return "";
      }
      if (m.board == 0) {
        if (m.door > 0 || m.opening) {
          start = m.door;
          return "handle";
        }
        if (y < 305) {
          m.bounce = .42f;
          play("knock");
        } else if (y < 445) {
          start = m.bolt;
          return "bolt";
        } else if (x < 165) {
          start = m.key;
          return "key";
        } else if (m.locked()) m.handle();
        else {
          start = 0;
          return "handle";
        }
      } else if (m.board == 1) {
        if (y < 412) {
          if (x < 135 && y < 240) {
            m.running = !m.running;
            play("click");
          } else {
            m.whistle = .65f;
            play("whistle");
          }
        } else if (x < 175) {
          start = m.lever;
          return "lever";
        } else {
          m.bell = .45f;
          play("bell");
        }
      } else {
        if (y > 540 && x < 250) {
          m.nextColor = max(0, min(3, Math.round((x - 79) / 40)));
          play("click");
        } else if (y < 127 || y > 565) m.launch();
        else if (y < 275 && x > 155) {
          m.gate = !m.gate;
          play("click");
        } else {
          m.spin = 370;
          play("roll");
          return "wheel";
        }
      }
      return "";
    }

    void drag(float x, float y) {
      float dx = x - x0, dy = y - y0;
      if (hypot(dx, dy) > 12) moved = true;
      if (moved) hold = 0;
      if (!moved || resting()) return;
      switch (control) {
        case "handle":
          m.dragging = true;
          m.door = Mechanisms.clamp(start - dx / 235);
          break;
        case "bolt":
          m.bolt = Mechanisms.clamp(start + dx / 135);
          break;
        case "key":
          m.key = Mechanisms.clamp(start + (dy - dx) / 90);
          break;
        case "lever":
          m.lever = Mechanisms.clamp(start + dy / 135);
          break;
        case "wheel":
          m.wheel += dx * 1.7f;
          if (abs(dx) > 1) m.spin = copySign(290f, dx);
          x0 = x;
          break;
      }
    }

    float snap(float v) {
      return !moved ? (v >= .5f ? 0 : 1) : v < .22f ? 0 : v > .78f ? 1 : v;
    }

    void release() {
      switch (control) {
        case "handle":
          if (moved) {
            m.opening = m.door > .5f;
            if (!m.opening && m.door == 0) m.closed();
            play(m.opening ? "chime" : "knock");
            return;
          }
          m.handle();
          return;
        case "bolt":
          m.bolt = snap(m.bolt);
          break;
        case "key":
          m.key = snap(m.key);
          break;
        case "lever":
          m.lever = snap(m.lever);
          break;
        default:
          return;
      }
      play("click");
    }
  }
}
