package com.alexgorbatchev.clickclack;

import static java.lang.Math.*;

abstract class Mechanisms {
  interface Feedback {
    void play(String sample);
  }

  // Integrate in short steps so a slow frame cannot throw a control past its stops.
  static final class Spring {
    float value, target, speed;

    Spring(float start) {
      set(start);
    }

    void set(float at) {
      value = target = at;
      speed = 0;
    }

    void advance(float dt, float rate, float damping) {
      speed += dt * rate * (rate * (target - value) - 2 * damping * speed);
      value += dt * speed;
      if (abs(value - target) < .001f && abs(speed) < .02f) set(target);
    }

    boolean moving() {
      return speed != 0 || value != target;
    }
  }

  final Feedback feedback;
  private Spring slide;
  private float start, alongX, alongY;
  float x0, y0;
  boolean moved;

  Mechanisms(Feedback feedback) {
    this.feedback = feedback;
  }

  static float clamp(float value) {
    return min(1, max(0, value));
  }

  final void step(float elapsed) {
    int count = max(1, (int) ceil(elapsed * 120));
    for (int i = 0; i < count; i++) advance(elapsed / count);
  }

  final void down(float x, float y) {
    x0 = x;
    y0 = y;
    moved = false;
    press(x, y);
  }

  void grab(Spring control, float dx, float dy) {
    slide = control;
    start = control.value;
    alongX = dx;
    alongY = dy;
  }

  final void move(float x, float y) {
    float dx = x - x0, dy = y - y0;
    if (!moved && hypot(dx, dy) < 9) return;
    moved = true;
    if (slide != null) slide.set(clamp(start + dx * alongX + dy * alongY));
    else drag(x, y);
  }

  final void up(boolean cancel) {
    if (slide != null) {
      if (!cancel) settle(slide);
      slide = null;
    }
    release(cancel);
  }

  void settle(Spring control) {
    float v = control.target;
    control.target = !moved ? (v < .5f ? 1 : 0) : v < .22f ? 0 : v > .78f ? 1 : v;
    feedback.play("click");
  }

  abstract void press(float x, float y);

  void drag(float x, float y) {}

  void release(boolean cancel) {}

  abstract void advance(float dt);

  abstract boolean moving();
}
