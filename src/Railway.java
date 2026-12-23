package com.alexgorbatchev.clickclack;

import static java.lang.Math.*;

final class Railway extends Mechanisms {
  final Spring lever = new Spring(1), arm = new Spring(1), button = new Spring(0);
  // Five complete driver revolutions leave the tail past the edge at wraparound.
  static final float PERIOD = 5 * 60 * (float) PI;
  float speed, travel, steam, ring, whistle;
  boolean running;

  Railway(Feedback feedback) {
    super(feedback);
  }

  @Override
  void press(float x, float y) {
    if (y < 416) {
      if (x < 137 && y < 219) {
        running = !running;
        feedback.play("click");
      } else {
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
  void release(boolean cancel) {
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
    speed = running ? min(126, speed + dt * 185) : max(0, speed - dt * 270);
    travel = (travel + speed * dt) % PERIOD;
    if (speed > 0 || whistle > 0) steam = (steam + dt * (.55f + speed / 160 + whistle * 1.7f)) % 1;
  }

  @Override
  boolean moving() {
    return running
        || speed + ring + whistle > 0
        || button.moving()
        || lever.moving()
        || arm.moving();
  }
}
