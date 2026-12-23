package com.alexgorbatchev.clickclack;

import android.graphics.Bitmap;
import android.graphics.Canvas;
import android.os.SystemClock;
import android.view.MotionEvent;
import android.widget.Button;
import android.widget.RadioButton;
import java.io.*;
import org.jacoco.agent.rt.RT;

public class PlayTest extends Game {
  static {
    System.setProperty("jacoco-agent.output", "none");
  }

  Canvas frame;
  boolean started;

  @Override
  public void onWindowFocusChanged(boolean focus) {
    super.onWindowFocusChanged(focus);
    if (focus && !started) {
      started = true;
      view.postDelayed(this::run, 500);
    }
  }

  void run() {
    String result = "PASS";
    try {
      frame = new Canvas(Bitmap.createBitmap(1080, 1171, Bitmap.Config.ARGB_8888));
      frame.scale(.5f, .5f);
      exercise();
      view.post(this::verifyTimer);
      return;
    } catch (Throwable e) {
      StringWriter trace = new StringWriter();
      e.printStackTrace(new PrintWriter(trace));
      result = trace.toString();
    }
    finishTest(result);
  }

  void finishTest(String result) {
    try (FileOutputStream data = openFileOutput("coverage.exec", 0)) {
      data.write(RT.getAgent().getExecutionData(false));
    } catch (Throwable e) {
      result += e.toString();
    }
    try (PrintWriter out = new PrintWriter(openFileOutput("result", 0))) {
      out.println(result);
    } catch (IOException ex) {
      throw new RuntimeException(ex);
    }
  }

  void check(boolean condition, String reason) {
    if (!condition) throw new AssertionError(reason);
  }

  void touch(int action, int[] ids, float... positions) {
    long now = SystemClock.uptimeMillis();
    MotionEvent.PointerProperties[] props = new MotionEvent.PointerProperties[ids.length];
    MotionEvent.PointerCoords[] coords = new MotionEvent.PointerCoords[ids.length];
    for (int i = 0; i < ids.length; i++) {
      props[i] = new MotionEvent.PointerProperties();
      props[i].id = ids[i];
      props[i].toolType = MotionEvent.TOOL_TYPE_FINGER;
      coords[i] = new MotionEvent.PointerCoords();
      coords[i].x = view.origin(ids[i] == 9 ? 1 : 0) + positions[i * 2] * view.scale;
      coords[i].y = view.top + positions[i * 2 + 1] * view.scale;
      coords[i].pressure = 1;
    }
    MotionEvent ev =
        MotionEvent.obtain(
            now,
            now,
            action,
            ids.length,
            props,
            coords,
            0,
            0,
            1,
            1,
            0,
            0,
            android.view.InputDevice.SOURCE_TOUCHSCREEN,
            0);
    try {
      view.dispatchTouchEvent(ev);
    } finally {
      ev.recycle();
    }
  }

  void event(int action, float x, float y) {
    touch(action, new int[] {3}, x, y);
  }

  void tap(float x, float y) {
    drag(x, y, x, y);
  }

  void drag(float x, float y, float u, float v) {
    event(MotionEvent.ACTION_DOWN, x, y);
    event(MotionEvent.ACTION_MOVE, u, v);
    event(MotionEvent.ACTION_UP, u, v);
  }

  void draw() {
    view.last = 0;
    view.onDraw(frame);
  }

  void step(Mechanisms toy, int frames) {
    for (int i = 0; i < frames; i++) toy.step(1f / 60);
  }

  void exercise() {
    check(
        roomy(2076, 2152, 330 / 160f) && roomy(2152, 2076, 390 / 160f), "both inner orientations");
    check(!roomy(1080, 2342, 399 / 160f) && !roomy(590, 590, 1), "one toy on smaller screens");
    view.arrange(1080, 2342);
    check(!view.dual && view.panes[view.focus].toy == 0, "cover starts on the door");
    door();
    train();
    marbles();
    fold();
    grownups();
  }

  void door() {
    Door d = view.door;
    check(d.locked(), "initial latch");
    tap(230, 500);
    check(d.shake > 0 && d.swing.target == 0, "locked handle");
    draw();
    tap(180, 120);
    check(d.peek > 0, "peek");
    drag(195, 375, 142, 375);
    check(d.bolt.value > .4f && d.bolt.value < .6f, "partial slide");
    draw();
    drag(142, 370, 35, 370);
    tap(240, 540);
    check(d.swing.target == 0, "key still locked");
    drag(100, 542, 200, 542);
    check(!d.locked(), "unlock");
    event(MotionEvent.ACTION_DOWN, 260, 535);
    event(MotionEvent.ACTION_MOVE, 156, 535);
    check(d.swing.value > .40f && d.swing.value < .49f, "hinge follows finger");
    draw();
    event(MotionEvent.ACTION_UP, 70, 535);
    step(d, 65);
    check(d.swing.value == 1, "drag open");
    draw();
    tap(150, 300);
    step(d, 72);
    check(d.swing.value == 0 && d.friend == 1, "close and change animal");
    for (int i = 0; i < 3; i++) {
      tap(220, 545);
      step(d, 60);
      draw();
      tap(240, 540);
      step(d, 60);
    }
    check(d.friend == 0, "all animals");
    tap(125, 375);
    tap(102, 530);
    check(d.locked(), "relock");
    step(d, 75);
    check(!d.moving(), "latch comes to rest");
  }

  void train() {
    tap(155, view.nav);
    Railway r = view.rail;
    check(view.panes[view.focus].toy == 1, "train tab");
    tap(89, 510);
    step(r, 5);
    check(r.lever.value < r.arm.value && r.arm.value < 1, "barrier follows lever");
    step(r, 70);
    check(r.lever.value == 0 && r.arm.value == 0, "raise barrier");
    drag(99, 480, 99, 650);
    step(r, 75);
    check(r.arm.value == 1, "lower barrier");
    tap(280, 536);
    tap(210, 228);
    check(r.ring > 0 && r.whistle > 0, "train sounds");
    tap(86, 150);
    step(r, 6);
    check(r.speed > 0 && r.speed < 126, "accelerate");
    draw();
    step(r, 162);
    draw();
    step(r, 840);
    check(r.travel > 0 && r.travel < Railway.PERIOD, "loop train");
    tap(35, 149);
    float before = r.travel;
    step(r, 5);
    check(r.travel != before && r.speed > 0 && r.speed < 126, "train coasts to a stop");
    step(r, 90);
    float stopped = r.travel;
    step(r, 10);
    check(stopped == r.travel && !r.moving(), "train rests");
  }

  void marbles() {
    tap(260, view.nav);
    Marbles m = view.marbles;
    check(view.panes[view.focus].toy == 2, "marble tab");
    for (int i = 0; i < 4; i++) {
      tap(63 + 54 * i - 23, 594);
      check(m.nextColor == i, "left edge of colour button");
      tap(63 + 54 * i + 23, 594);
      check(m.nextColor == i, "right edge of colour button");
    }
    tap(212, 63);
    tap(190, 83);
    check(m.balls.size() == 1 && m.balls.get(0).color == 3, "chosen ball and dispenser debounce");
    for (int i = 0; i < 5; i++) {
      step(m, 60);
      tap(212, 63);
    }
    step(m, 120);
    draw();
    check(!m.moving() && m.balls.size() == 6, "closed gate comes to rest");
    for (int i = 1; i < 6; i++)
      check(m.balls.get(i - 1).distance - m.balls.get(i).distance >= 38.99f, "ball spacing");
    tap(264, 194);
    step(m, 3);
    check(m.gate.value > 0 && m.gate.value < 1, "swing gate");
    boolean[] heard = new boolean[3];
    boolean bounce = false, reward = false;
    for (int n = 0; n < 750; n++) {
      step(m, 1);
      if (n % 50 == 0) draw();
      if (m.sparkle > 0) reward = true;
      for (int i = 0; i < 3; i++) heard[i] |= m.bells[i].value > 1;
      Marbles.Ball prior = null;
      for (Marbles.Ball ball : m.balls) {
        bounce |= ball.height > 1;
        if (prior != null)
          check(
              Math.hypot(prior.x() - ball.x(), prior.y() - ball.y()) >= 36, "no overlaps at drops");
        prior = ball;
      }
    }
    check(heard[0] && heard[1] && heard[2], "each chime struck");
    check(bounce && reward && m.angle > 0, "bounce, pinwheel and cup");
    check(m.balls.isEmpty() && !m.moving(), "all balls collected");
    // Let the second ball reach the lip just as the first one bounces.
    tap(299, 154);
    step(m, 60);
    for (int frame = 0; frame < 500; frame++) {
      if (frame < 180 && frame % 42 == 0) tap(224, 74);
      if (frame == 83) tap(291, 156);
      step(m, 1);
      for (int i = 1; i < m.balls.size(); i++) {
        Marbles.Ball a = m.balls.get(i - 1), b = m.balls.get(i);
        check(
            Math.hypot(a.x() - b.x(), a.y() - b.y()) >= 36, "turn clearance during rapid releases");
      }
    }
    check(m.balls.isEmpty(), "rapid releases drain");
    tap(125, 446);
    check(m.bells[0].speed > 0, "ring by hand");
    float wheel = m.angle;
    drag(205, 325, 275, 340);
    check(m.angle > wheel && m.spin > 0, "hand spin");
    step(m, 60);
    check(m.spin == 0, "wheel friction");
  }

  void fold() {
    tap(155, view.nav);
    tap(55, view.nav);
    view.arrange(2076, 2152);
    check(view.dual && view.panes[0].toy == 0 && view.panes[1].toy == 1, "unfold restores pair");
    draw();
    int[] both = {3, 9};
    event(MotionEvent.ACTION_DOWN, 195, 372);
    touch(
        MotionEvent.ACTION_POINTER_DOWN | (1 << MotionEvent.ACTION_POINTER_INDEX_SHIFT),
        both,
        195,
        372,
        95,
        604);
    touch(MotionEvent.ACTION_MOVE, both, 85, 372, 95, 535);
    check(
        view.door.bolt.value == 0 && view.rail.lever.value < .5f && view.rail.lever.value > .3f,
        "two hands control two toys");
    touch(MotionEvent.ACTION_POINTER_UP, both, 85, 372, 95, 535);
    touch(MotionEvent.ACTION_UP, new int[] {9}, 95, 480);
    check(
        view.rail.lever.target == 0 && view.focus == 1,
        "second pointer continues after reindexing");
    view.arrange(1080, 2342);
    check(!view.dual && view.panes[view.focus].toy == 1, "fold follows last touch");
    tap(90, 155);
    step(view.rail, 30);
    float travel = view.rail.travel;
    view.arrange(2152, 2076);
    check(
        view.dual && view.rail.running && view.rail.travel == travel && view.door.bolt.value == 0,
        "progress survives resize");
    tap(200, view.nav);
    check(view.panes[0].toy == 1 && view.panes[1].toy == 0, "choosing visible toy swaps boards");
    draw();
    touch(MotionEvent.ACTION_DOWN, new int[] {9}, 355, view.nav);
    check(view.hold > 0, "only outer gear starts timer");
    view.arrange(1080, 2342);
    check(view.hold == 0 && view.panes[1].pointer == -1, "resizing releases touches");
    tap(260, view.nav);
    check(prefs.getInt("board", -1) == 2 && prefs.getInt("other", -1) == 0, "remember boards");
  }

  void grownups() {
    tap(355, view.nav);
    check(dialog == null, "short tap excluded");
    event(MotionEvent.ACTION_DOWN, 355, view.nav);
    event(MotionEvent.ACTION_MOVE, 250, view.nav);
    check(view.hold == 0, "moving away cancels hold");
    event(MotionEvent.ACTION_UP, 250, view.nav);
    event(MotionEvent.ACTION_DOWN, 355, view.nav);
    view.hold = SystemClock.uptimeMillis() - 1900;
    draw();
    check(dialog.isShowing(), "parent hold");
    ((RadioButton) dialog.findViewById(105)).performClick();
    Button start = dialog.getButton(-1);
    start.performClick();
  }

  void verifyTimer() {
    try {
      check(minutes == 5 && !resting(), "timer armed");
      long end = deadline;
      view.arrange(2076, 2152);
      check(end == deadline, "unfold does not reset play time");
      deadline = 1;
      view.timeout.run();
      draw();
      tap(98, view.nav);
      check(
          view.panes[0].toy == 2 && !view.getKeepScreenOn(),
          "sleep blocks input and releases wake lock");
      touch(MotionEvent.ACTION_DOWN, new int[] {9}, 355, view.nav);
      touch(MotionEvent.ACTION_CANCEL, new int[] {9}, 355, view.nav);
      check(view.hold == 0, "cancel parent hold");
      finishTest("PASS");
    } catch (Throwable e) {
      finishTest(e.toString());
    }
  }
}
