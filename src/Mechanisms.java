package com.alexgorbatchev.clickclack;

import static java.lang.Math.*;

import java.util.ArrayList;

final class Mechanisms {
  interface Feedback {
    void play(String sample);
  }

  final Feedback feedback;
  int board, friend, nextColor;
  float spin, gateLift;
  float bolt = 1, door, key = 1, shake, bounce, bell, whistle, lever, travel, wheel, dispenser;
  boolean revealed, opening, dragging, running, gate, waiting;
  final ArrayList<Marble> balls = new ArrayList<>();
  static final float[] X = {60, 340, 340, 60, 60, 340, 340};
  static final float[] Y = {146, 216, 308, 378, 470, 540, 600};

  static final class Marble {
    int segment, color;
    float distance, speed;

    Marble(int color) {
      this.color = color;
    }

    float x() {
      return position(X);
    }

    float y() {
      return position(Y);
    }

    float position(float[] axis) {
      return axis[segment] + (axis[segment + 1] - axis[segment]) * distance / length(segment);
    }
  }

  static float length(int i) {
    return (float) hypot(X[i + 1] - X[i], Y[i + 1] - Y[i]);
  }

  Mechanisms(Feedback feedback) {
    this.feedback = feedback;
  }

  void sound(String s) {
    feedback.play(s);
  }

  static float clamp(float v) {
    return max(0, min(1, v));
  }

  boolean locked() {
    return bolt > .04f || key > .04f;
  }

  void handle() {
    if (opening || door > 0) {
      opening = false;
      sound("knock");
    } else if (locked()) {
      shake = .45f;
      sound("rattle");
    } else {
      opening = true;
      sound("chime");
    }
  }

  void closed() {
    if (revealed) friend = (friend + 1) % 4;
    revealed = false;
  }

  void launch() {
    dispenser = .22f;
    if (balls.size() < 8
        && (balls.isEmpty()
            || balls.get(balls.size() - 1).segment > 0
            || balls.get(balls.size() - 1).distance > 39)) {
      balls.add(new Marble(nextColor));
      nextColor = (nextColor + 1) % 4;
      sound("pop");
    } else sound("knock");
  }

  void step(float dt) {
    shake = max(0, shake - dt);
    bounce = max(0, bounce - dt);
    bell = max(0, bell - dt);
    whistle = max(0, whistle - dt);
    dispenser = max(0, dispenser - dt);
    if (board == 0 && door > .5f) revealed = true;
    if (board == 0 && !dragging) {
      float old = door;
      door = clamp(door + (opening ? 1 : -1) * dt * 2);
      if (old > 0 && door == 0) {
        closed();
        sound("click");
      }
    } else if (board == 1 && running) {
      travel = (travel + dt * 122) % 860;
    } else if (board == 2) {
      gateLift = clamp(gateLift + (gate ? 1 : -1) * dt * 6);
      wheel += spin * dt;
      spin = copySign(max(0, abs(spin) - dt * 520), spin);
      advanceBalls(dt);
    }
  }

  void advanceBalls(float dt) {
    waiting = false;
    Marble front = null;
    for (int i = 0; i < balls.size(); ) {
      Marble b = balls.get(i);
      boolean fall = b.segment % 2 == 1;
      b.speed = min(480, b.speed + dt * (fall ? 950 : 180));
      // Process the leading ball first so followers can queue at the gate and each drop.
      float limit = length(b.segment);
      if ((!gate || gateLift < .85f) && b.segment == 0 && b.distance <= 220) limit = 220;
      if (front != null) {
        if (front.segment == b.segment) limit = min(limit, front.distance - 38);
        else if (front.segment == b.segment + 1 && front.distance < 38)
          limit = min(limit, length(b.segment) - 38);
      }
      float old = b.distance;
      b.distance = max(old, min(limit, b.distance + dt * b.speed));
      if (b.segment == 2 && b.distance >= 101 && old < 184) wheel += (b.distance - old) * 1.35f;
      if (b.distance >= length(b.segment)) {
        if (++b.segment == X.length - 1) {
          balls.remove(i);
          sound("chime");
          bounce = .4f;
          continue;
        }
        b.distance = 0;
        if (fall) {
          b.speed = 55;
          sound("knock");
        }
      } else if (b.distance == limit) {
        if (b.speed > 40) sound("click");
        b.speed = 0;
        waiting = true;
      }
      front = b;
      i++;
    }
  }
}
