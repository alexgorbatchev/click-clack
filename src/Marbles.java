package com.alexgorbatchev.clickclack;

import static java.lang.Math.*;

import java.util.ArrayList;

final class Marbles extends Mechanisms {
  static final float[] X = {61, 303, 346, 94, 54, 303, 331};
  static final float[] Y = {143, 204, 301, 367, 458, 521, 594};
  static final float[] BELL_X = {126, 202, 278};
  static final String[] NOTES = {"low", "mid", "high"};
  static final float GRAVITY = 1120;
  final Spring gate = new Spring(0), button = new Spring(0), cup = new Spring(0);
  final Spring[] bells = {new Spring(0), new Spring(0), new Spring(0)};
  final Spring[] clappers = {new Spring(0), new Spring(0), new Spring(0)};
  final ArrayList<Ball> balls = new ArrayList<>();
  int nextColor, handBell = -1;
  float spin, angle, sparkle, lastX, feed;
  boolean hand;

  static final class Ball {
    final int color;
    int segment;
    float distance, speed, height, bounce, rotation, air, flightTime;
    boolean waiting;

    Ball(int color) {
      this.color = color;
    }

    boolean falling() {
      return segment % 2 == 1;
    }

    float length() {
      float dx = X[segment + 1] - X[segment], dy = Y[segment + 1] - Y[segment];
      return falling() ? dy : (float) hypot(dx, dy);
    }

    float x() {
      float progress = distance / length();
      if (falling()) {
        // A ball leaves the lip with horizontal momentum and meets the curved guide.
        float remaining = 1 - clamp(air / flightTime);
        progress = 1 - remaining * remaining;
      }
      return X[segment] + (X[segment + 1] - X[segment]) * progress;
    }

    float y() {
      return Y[segment] + (Y[segment + 1] - Y[segment]) * distance / length() - height;
    }

    void drop() {
      speed *= .24f;
      air = 0;
      flightTime = ((float) sqrt(speed * speed + 2 * GRAVITY * length()) - speed) / GRAVITY;
    }
  }

  Marbles(Feedback feedback) {
    super(feedback);
  }

  @Override
  void press(float x, float y) {
    if (y > 550 && x < 263) {
      nextColor = max(0, min(3, round((x - 63) / 54)));
      feedback.play("click");
    } else if (y < 125 || y > 565) {
      launch();
    } else if (y < 260 && x > 160) {
      gate.target = 1 - gate.target;
      feedback.play("click");
    } else if (y > 404 && y < 495 + (x - 126) * .24f && x > 85 && x < 322) {
      handBell = max(0, min(2, round((x - 126) / 76)));
      ring(handBell, 1);
    } else {
      lastX = x;
      hand = true;
      spin = 430;
      feedback.play("roll");
    }
  }

  void ring(int index, int direction) {
    bells[index].speed = 690 * direction;
    feedback.play(NOTES[index]);
  }

  @Override
  void drag(float x, float y) {
    if (handBell >= 0 && y > 383 && y < 544) {
      // Cross each boundary once, even if a fast sweep skips a whole bell.
      // A small overlap keeps tiny finger tremors from repeating a note.
      while (handBell < BELL_X.length - 1 && x > BELL_X[handBell] + 44) ring(++handBell, 1);
      while (handBell > 0 && x < BELL_X[handBell] - 44) ring(--handBell, -1);
    }
    if (!hand) return;
    float dx = x - lastX;
    angle += dx * 1.7f;
    if (abs(dx) > 1) spin = copySign(325, dx);
    lastX = x;
  }

  @Override
  void release(boolean cancel) {
    handBell = -1;
    hand = false;
    button.target = 0;
  }

  void launch() {
    button.target = 1;
    button.speed = 15;
    Ball last = balls.isEmpty() ? null : balls.get(balls.size() - 1);
    if (balls.size() >= 8 || (last != null && last.segment == 0 && last.distance < 39)) {
      feedback.play("knock");
      return;
    }
    balls.add(new Ball(nextColor));
    nextColor = (nextColor + 1) % 4;
    feed = .22f;
    feedback.play("pop");
  }

  @Override
  void advance(float dt) {
    gate.advance(dt, 16, .68f);
    button.advance(dt, 25, .61f);
    cup.advance(dt, 23, .44f);
    sparkle = max(0, sparkle - dt);
    feed = max(0, feed - dt);
    for (int i = 0; i < bells.length; i++) {
      Spring shell = bells[i], clapper = clappers[i];
      shell.advance(dt, 16, .25f);
      clapper.advance(dt, 22, .19f);
      // The weight hangs free until the lip catches it, then rebounds inside the bell.
      float gap = clapper.value - shell.value;
      if (abs(gap) > 23) {
        clapper.value = shell.value + copySign(23, gap);
        clapper.speed = shell.speed - .52f * (clapper.speed - shell.speed);
      }
    }
    angle += spin * dt;
    spin = copySign(max(0, abs(spin) - dt * 435), spin);
    Ball front = null;
    for (int i = 0; i < balls.size(); ) {
      Ball ball = balls.get(i);
      if (advanceBall(ball, front, dt)) {
        front = ball;
        i++;
      } else {
        balls.remove(i);
        sparkle = .58f;
        cup.speed = 135;
        feedback.play("chime");
      }
    }
  }

  boolean advanceBall(Ball b, Ball front, float dt) {
    float length = b.length(), limit = length;
    // Process leaders first. Reserve space on the far side of each corner as well.
    if (b.segment == 0 && gate.value < .8f && b.distance <= 209) limit = 209;
    if (front != null) {
      if (front.segment == b.segment) limit = min(limit, front.distance - 39);
      else if (front.segment == b.segment + 1) {
        // The chute turns back on itself. Leave room for the leading marble's
        // bounce before the next marble can roll off the lip.
        float clearance = front.falling() ? front.distance * .48f : front.distance;
        limit = min(limit, length - 39 + clearance);
      }
    }
    boolean fall = b.falling();
    b.speed = min(530, b.speed + dt * (fall ? GRAVITY : 183));
    float old = b.distance;
    b.distance = max(old, min(limit, old + dt * b.speed));
    b.waiting = b.distance == limit && limit < length;
    float moved = b.distance - old;
    if (fall) b.air += moved / max(b.speed, .01f);
    else {
      b.rotation += moved * (b.segment == 2 ? -1 : 1) * (180f / (float) PI / 18);
      if (b.height > 0 || b.bounce > 0) {
        b.bounce -= dt * GRAVITY;
        b.height = max(0, b.height + dt * b.bounce);
        if (b.height == 0) b.bounce = 0;
      }
      if (b.segment == 2 && old < 137 && b.distance >= 137) spin = 380;
      if (b.segment == 4) {
        for (int j = 0; j < BELL_X.length; j++) {
          float at = (BELL_X[j] - X[4]) * length / (X[5] - X[4]);
          if (old < at && b.distance >= at) ring(j, 1);
        }
      }
    }
    if (b.distance == length) {
      b.distance = 0;
      if (++b.segment == X.length - 1) return false;
      if (fall) {
        b.bounce = b.speed * .26f;
        b.speed *= .28f;
        feedback.play("knock");
      } else b.drop();
    } else if (b.waiting) {
      if (b.speed > 40) feedback.play("click");
      b.speed = 0;
    }
    return true;
  }

  @Override
  boolean moving() {
    if (spin != 0 || feed + sparkle > 0 || gate.moving() || button.moving() || cup.moving())
      return true;
    for (int i = 0; i < bells.length; i++)
      if (bells[i].moving() || clappers[i].moving()) return true;
    for (Ball b : balls) if (!b.waiting || b.height > 0) return true;
    return false;
  }
}
