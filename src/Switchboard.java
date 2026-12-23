package com.alexgorbatchev.clickclack;

import static java.lang.Math.*;

// A fairground wheel driven by a crank. Each switch lights a third of the bulbs, and a lit
// bulb plays its note as it passes the bell, so the lights choose the tune and the crank its tempo.
final class Switchboard extends Mechanisms {
  static final float HUB_X = 200, HUB_Y = 196, RADIUS = 116;
  static final float CRANK_X = 104, CRANK_Y = 533;
  static final float[] ROWS = {455, 533, 611};
  static final String[] NOTES = {"low", "mid", "high"};
  static final int BULBS = 12, CARS = 4;
  // Four turns of the crank carry the wheel round once.
  static final float GEARING = 4, PERIOD = 360 * GEARING;
  static final float FULL = 460, TOP_SPEED = 520, KICK = 190;
  private static final float BRAKE_DELAY = .28f;
  // Pendulum constants, in board units.
  private static final float FALL = 900, HANGER = 60, SWAY = .28f;

  final Spring[] levers = {new Spring(0), new Spring(0), new Spring(0)};
  final boolean[] on = new boolean[3];
  final float[] glow = new float[BULBS], flash = new float[BULBS];
  final float[] tilt = new float[CARS], hop = new float[CARS];
  final Spring gong = new Spring(0), grip = new Spring(0);
  float turn, speed, power, burst;
  private final float[] since = {9, 9, 9}, tiltSpeed = new float[CARS];
  private float aim, centerX, centerY, ratio, lastX, lastY, leverStart, held, quiet;
  private int lever = -1;
  private boolean turning, dragged, ready = true;

  Switchboard(Feedback feedback) {
    super(feedback);
  }

  float wheel() {
    return turn / GEARING;
  }

  // Degrees clockwise from the top of the wheel, where the bell hangs.
  static float bulbAngle(int bulb) {
    return 15 + 30 * bulb;
  }

  static int color(int bulb) {
    return 2 - bulb % 3;
  }

  float carX(int car) {
    return HUB_X + RADIUS * (float) sin(toRadians(90 * car + wheel()));
  }

  float carY(int car) {
    return HUB_Y - RADIUS * (float) cos(toRadians(90 * car + wheel()));
  }

  @Override
  void press(float x, float y) {
    if (y < 404) {
      if (y < 70 && abs(x - HUB_X) < 44) {
        strike(420);
        feedback.play("bell");
        return;
      }
      take(HUB_X, HUB_Y, GEARING);
      int car = carAt(x, y);
      if (car >= 0) {
        hop[car] = 1;
        tiltSpeed[car] += x < carX(car) ? -3.4f : 3.4f;
        feedback.play("pop");
      } else feedback.play("click");
    } else if (x < 208) {
      take(CRANK_X, CRANK_Y, 1);
      grip.target = 1;
      grip.speed = 12;
      feedback.play("click");
    } else {
      // Throw on touch. A finger that keeps sliding can still carry the lever back.
      lever = y < 494 ? 0 : y < 572 ? 1 : 2;
      leverStart = on[lever] ? 0 : 1;
      flip(lever, !on[lever]);
      levers[lever].target = leverStart;
    }
    lastX = x;
    lastY = y;
  }

  private int carAt(float x, float y) {
    for (int i = 0; i < CARS; i++) {
      if (abs(x - carX(i)) < 50 && abs(y - carY(i) - 42) < 56) return i;
    }
    return -1;
  }

  private void take(float x, float y, float gearing) {
    turning = true;
    dragged = false;
    held = 0;
    centerX = x;
    centerY = y;
    ratio = gearing;
  }

  private void flip(int index, boolean lit) {
    if (on[index] == lit) return;
    on[index] = lit;
    since[index] = 0;
    feedback.play("click");
    if (lit) feedback.play(NOTES[index]);
  }

  private void strike(float force) {
    gong.speed = copySign(force, gong.speed);
  }

  @Override
  void drag(float x, float y) {
    if (lever >= 0) {
      float at = clamp(leverStart + (x - x0) / 64);
      levers[lever].target = at;
      if (at > .6f) flip(lever, true);
      if (at < .4f) flip(lever, false);
    } else if (turning) {
      if (!dragged) {
        dragged = true;
        aim = turn;
      }
      // Follow the push across the rim. Near the axle a small slide must not whip it round.
      float rx = (x + lastX) / 2 - centerX, ry = (y + lastY) / 2 - centerY;
      float reach = max(rx * rx + ry * ry, 34 * 34);
      float angle = (rx * (y - lastY) - ry * (x - lastX)) / reach;
      aim += ratio * (float) toDegrees(max(-1.2f, min(1.2f, angle)));
    }
    lastX = x;
    lastY = y;
  }

  @Override
  void release(boolean cancel) {
    if (lever >= 0) levers[lever].target = on[lever] ? 1 : 0;
    if (turning && !cancel) {
      if (dragged) {
        // A quick flick can begin and end between two frames. Carry through the
        // part of the pull that the spring has not yet had time to follow.
        float pending = (aim - turn) * 12;
        if (abs(pending) > abs(speed)) speed = pending;
      } else if (held < BRAKE_DELAY) {
        speed += speed < -20 ? -KICK : KICK;
        feedback.play("roll");
      }
    }
    if (turning) speed = max(-TOP_SPEED, min(TOP_SPEED, speed));
    lever = -1;
    turning = dragged = false;
    grip.target = 0;
  }

  @Override
  void advance(float dt) {
    if (dt <= 0) return;
    for (Spring s : levers) s.advance(dt, 34, .5f);
    grip.advance(dt, 30, .6f);
    gong.advance(dt, 17, .16f);
    burst = max(0, burst - dt * 1.1f);
    quiet = max(0, quiet - dt);
    float before = speed;
    rotate(dt);
    float target = min(1, abs(speed) / FULL);
    power += (target - power) * (1 - (float) exp(-dt * (target > power ? 7 : 1.7f)));
    if (power < .004f && speed == 0) power = 0;
    if (power > .93f && ready) {
      ready = false;
      burst = 1;
      strike(620);
      for (int i = 0; i < CARS; i++) hop[i] = 1;
      feedback.play("bell");
    } else if (power < .6f) ready = true;
    for (int i = 0; i < 3; i++) since[i] = min(9, since[i] + dt);
    for (int i = 0; i < BULBS; i++) {
      // The four bulbs of a color catch one after another around the rim.
      int c = color(i);
      if (since[c] >= i / 3 * .075f)
        glow[i] += max(-dt * 6, min(dt * 11, (on[c] ? 1 : 0) - glow[i]));
      flash[i] = max(0, flash[i] - dt * 2.6f);
    }
    float omega = (float) toRadians(speed / GEARING);
    sway(dt, omega, (float) toRadians((speed - before) / GEARING) / dt);
  }

  private void rotate(float dt) {
    float old = turn;
    if (dragged) {
      // The finger pulls through a stiff spring, so the heavy wheel leans into each push.
      speed += dt * 27 * (27 * (aim - turn) - 2 * .92f * speed);
      speed = max(-1100, min(1100, speed));
      if (abs(aim - turn) < .02f && abs(speed) < 1) speed = 0;
    } else {
      if (turning) held += dt;
      float drag = turning && held >= BRAKE_DELAY ? 420 + 4 * abs(speed) : 30 + .22f * abs(speed);
      speed = copySign(max(0, abs(speed) - dt * drag), speed);
    }
    turn += speed * dt;
    if (dragged && quiet == 0 && floor(turn / 45) != floor(old / 45)) {
      quiet = .055f;
      feedback.play("ratchet");
    }
    for (int i = 0; i < BULBS; i++) {
      float at = bulbAngle(i);
      if (floor((turn / GEARING + at) / 360) == floor((old / GEARING + at) / 360)) continue;
      // Rocking a bulb back and forth under the bell should not stutter.
      if (!on[color(i)] || flash[i] > .5f) continue;
      flash[i] = 1;
      strike(150);
      feedback.play(NOTES[color(i)]);
    }
    float laps = (float) floor(turn / PERIOD) * PERIOD;
    turn -= laps;
    aim -= laps;
  }

  private void sway(float dt, float omega, float push) {
    for (int i = 0; i < CARS; i++) {
      double a = toRadians(90 * i + wheel());
      float s = (float) sin(a), c = (float) cos(a);
      float sideways = RADIUS * SWAY * (push * c - omega * omega * s);
      float t = tilt[i];
      tiltSpeed[i] -=
          dt * ((FALL * (float) sin(t) + sideways * (float) cos(t)) / HANGER + 1.5f * tiltSpeed[i]);
      tilt[i] = max(-.6f, min(.6f, t + dt * tiltSpeed[i]));
      if (speed == 0 && abs(tilt[i]) < .002f && abs(tiltSpeed[i]) < .01f)
        tilt[i] = tiltSpeed[i] = 0;
      hop[i] = max(0, hop[i] - dt * 1.7f);
    }
  }

  @Override
  boolean moving() {
    if (turning && !dragged && held < BRAKE_DELAY) return true;
    if (speed != 0 || power + burst > 0 || (dragged && abs(aim - turn) > .02f)) return true;
    if (gong.moving() || grip.moving()) return true;
    for (Spring s : levers) if (s.moving()) return true;
    for (int i = 0; i < BULBS; i++) {
      if (flash[i] > 0 || glow[i] != (on[color(i)] ? 1 : 0)) return true;
    }
    for (int i = 0; i < CARS; i++) {
      if (hop[i] > 0 || tilt[i] != 0 || tiltSpeed[i] != 0) return true;
    }
    return false;
  }
}
