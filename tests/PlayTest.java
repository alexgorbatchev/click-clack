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
      frame = new Canvas(Bitmap.createBitmap(400, 780, Bitmap.Config.ARGB_8888));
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

  void event(int action, float x, float y) {
    long now = SystemClock.uptimeMillis();
    MotionEvent ev =
        MotionEvent.obtain(
            now, now, action, view.left + x * view.scale, view.top + y * view.scale, 0);
    view.dispatchTouchEvent(ev);
    ev.recycle();
  }

  void tap(float x, float y) {
    drag(x, y, x, y);
  }

  void drag(float x, float y, float u, float v) {
    event(0, x, y);
    event(2, u, v);
    event(1, u, v);
  }

  void draw() {
    view.onDraw(frame);
  }

  void step(int frames) {
    for (int i = 0; i < frames; i++) view.m.step(1f / 60);
  }

  void exercise() {
    Mechanisms m = view.m;
    check(m.board == 0 && m.locked(), "initial latch");
    tap(230, 500);
    check(m.shake > 0 && !m.opening, "locked handle");
    draw();
    tap(180, 120);
    check(m.bounce > 0, "peek");
    drag(200, 375, 135, 375);
    check(m.bolt > .4 && m.bolt < .6, "partial slide");
    draw();
    drag(150, 370, 35, 370);
    tap(240, 540);
    check(!m.opening, "key still locked");
    drag(100, 542, 200, 542);
    check(!m.locked(), "unlock");
    drag(260, 535, 70, 535);
    step(40);
    check(m.door == 1, "drag open");
    draw();
    tap(150, 300);
    step(40);
    check(m.door == 0 && m.friend == 1, "close and change animal");
    for (int i = 0; i < 3; i++) {
      tap(220, 545);
      step(40);
      draw();
      tap(240, 540);
      step(40);
    }
    check(m.friend == 0, "all animals");
    tap(125, 375);
    tap(102, 530);
    check(m.locked(), "relock");
    tap(145, 720);
    check(m.board == 1, "train tab");
    drag(99, 480, 99, 650);
    check(m.lever == 1, "lower barrier");
    draw();
    tap(89, 510);
    check(m.lever == 0, "raise barrier");
    tap(280, 536);
    tap(210, 228);
    check(m.bell > 0 && m.whistle > 0, "train sounds");
    tap(86, 150);
    draw();
    step(1000);
    check(m.travel > 0 && m.travel < 860, "loop train");
    tap(35, 149);
    float position = m.travel;
    step(5);
    check(m.travel == position, "stop train");
    tap(260, 720);
    tap(199, 585);
    check(m.nextColor == 3, "choose yellow");
    tap(212, 63);
    tap(190, 83);
    check(m.balls.size() == 1 && m.balls.get(0).color == 3, "chosen ball, debounce dispenser");
    for (int i = 0; i < 5; i++) {
      step(60);
      tap(212, 63);
    }
    step(120);
    draw();
    check(m.waiting && m.balls.size() == 6, "closed gate queue");
    for (int i = 1; i < 6; i++)
      check(m.balls.get(i - 1).distance - m.balls.get(i).distance >= 37.99f, "ball spacing");
    tap(299, 154);
    step(3);
    check(m.gateLift > 0 && m.gateLift < 1, "swing gate");
    step(147);
    draw();
    check(m.wheel > 0, "turn wheel");
    step(600);
    check(m.balls.isEmpty(), "all balls collected");
    float wheel = m.wheel;
    drag(205, 325, 275, 340);
    check(m.wheel > wheel, "hand spin");
    step(60);
    check(m.spin == 0, "wheel friction");
    tap(355, 720);
    check(dialog == null, "short tap excluded");
    event(0, 355, 720);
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
      deadline = 1;
      view.timeout.run();
      draw();
      tap(54, 720);
      check(view.m.board == 2, "sleep blocks input");
      event(0, 355, 720);
      event(3, 355, 720);
      check(view.hold == 0, "cancel parent hold");
      finishTest("PASS");
    } catch (Throwable e) {
      finishTest(e.toString());
    }
  }
}
