package com.alexgorbatchev.clickclack;

import static java.lang.Math.*;

final class Railway extends Mechanisms {
  final Spring lever = new Spring(1), arm = new Spring(1), button = new Spring(0);
  // Five complete driver revolutions leave the tail past the edge at wraparound.
  static final float PERIOD = 5 * 60 * (float) PI;
  static final float HINGE_X = 62, HINGE_Y = 370, ARC = 64;
  float speed, travel, steam, ring, whistle;
  float grabOffset, lastX, pushTime, wheelDistance;
  boolean running, lifting, onTrack, pushing;

  Railway(Feedback feedback) {
    super(feedback);
  }

  float armAngle() {
    return -ARC * (1 - arm.value);
  }

  // Test against the rotated stripe, including a finger's width around its edges.
  boolean touchesArm(float x, float y) {
    double angle = toRadians(armAngle());
    float dx = x - HINGE_X, dy = y - HINGE_Y;
    double along = dx * cos(angle) + dy * sin(angle);
    return along >= -26 && along <= 338 && abs(dy * cos(angle) - dx * sin(angle)) < 34;
  }

  float position(float x, float y) {
    return 1 + (float) toDegrees(atan2(y - HINGE_Y, max(1, x - HINGE_X))) / ARC;
  }

  @Override
  void press(float x, float y) {
    if (touchesArm(x, y)) {
      lifting = true;
      arm.set(clamp(arm.value));
      lever.set(arm.value);
      grabOffset = arm.value - position(x, y);
    } else if (y < 416) {
      if (x < 137 && y < 219) {
        running = !running;
        feedback.play("click");
      } else {
        onTrack = y > 115 && y < 338;
        lastX = x;
        pushTime = 0;
        whistle = .86f;
        feedback.play("whistle");
      }
    } else if (x < 171) {
      grab(lever, 0, 1f / 124);
    } else {
      button.target = 1;
      button.speed = 14;
      ring = .86f;
      feedback.play("bell");
    }
  }

  @Override
  void drag(float x, float y) {
    if (lifting) {
      arm.set(clamp(grabOffset + position(x, y)));
      lever.set(arm.value);
    } else if (onTrack && (pushing || abs(x - x0) >= 9)) {
      float distance = lastX - x;
      if (distance == 0) return;
      lastX = x;
      if (!pushing) speed = 0;
      pushing = true;
      roll(distance);
      // Integrate a constant push between touch samples with the same drag as
      // a resting hand. One slow frame should not turn into a much longer fling.
      float impulse = pushTime > 0 ? (float) -expm1(-12 * pushTime) / pushTime : 12;
      speed = max(-240, min(240, speed + impulse * distance));
      pushTime = 0;
    }
  }

  void roll(float distance) {
    travel = (travel + distance) % PERIOD;
    if (travel < 0) travel += PERIOD;
    wheelDistance += abs(distance);
    if (wheelDistance >= PERIOD / 10) {
      wheelDistance %= PERIOD / 10;
      feedback.play("chuff");
    }
  }

  @Override
  void release(boolean cancel) {
    if (lifting && !cancel) settle(lever);
    if (cancel && pushing) speed = 0;
    lifting = onTrack = pushing = false;
    button.target = 0;
  }

  @Override
  void advance(float dt) {
    lever.advance(dt, 15, .69f);
    arm.target = lever.value;
    arm.advance(dt, 19, .64f);
    button.advance(dt, 25, .6f);
    ring = max(0, ring - dt);
    whistle = max(0, whistle - dt);
    if (onTrack) pushTime += dt;
    if (pushing) {
      speed *= (float) exp(-12 * dt);
      if (abs(speed) < .5f) speed = 0;
    } else {
      float motor = running ? 126 : 0;
      float acceleration = running && speed >= 0 ? 185 : 270;
      if (speed < motor) speed = min(motor, speed + dt * acceleration);
      else speed = max(motor, speed - dt * 270);
      roll(speed * dt);
    }
    if (speed != 0 || whistle > 0)
      steam = (steam + dt * (.55f + abs(speed) / 160 + whistle * 1.7f)) % 1;
  }

  @Override
  boolean moving() {
    return (running && !pushing)
        || speed != 0
        || ring + whistle > 0
        || button.moving()
        || lever.moving()
        || arm.moving();
  }
}
