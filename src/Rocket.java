package com.alexgorbatchev.clickclack;

import static java.lang.Math.*;

// The throttle sets the height, so the rocket always does what the lever does. The guarded button
// is the shortcut: it throws the lever itself and loops the rocket through space.
final class Rocket extends Mechanisms {
  static final float X = 200, CRUISE = .16f, STEER = 105;
  private static final float LOOP = 2.3f;

  final Spring lever = new Spring(0), cover = new Spring(0), button = new Spring(0);
  final Spring legs = new Spring(1), steer = new Spring(0);
  boolean lamp;
  int friend;
  float height, climb, burn, boost, drift, dust, hop, flicker;
  private float hum, touchX;
  private boolean steering;

  Rocket(Feedback feedback) {
    super(feedback);
  }

  // Leaving the pad, the rocket climbs up the picture until the scenery starts to fall away.
  float y() {
    return 268 - 62 * min(1, height / CRUISE);
  }

  float roll() {
    float t = 1 - boost / LOOP;
    float turn = boost > 0 ? 360 * t * t * (3 - 2 * t) : 0;
    return turn + max(-24, min(24, steer.speed * .12f));
  }

  @Override
  void press(float x, float y) {
    if (y < 412) {
      if (abs(x - X - steer.value) < 74 && abs(y - y()) < 125) {
        hop = 1;
        feedback.play("pop");
      }
      steering = true;
      touchX = steer.value - x;
    } else if (x < 122) {
      grab(lever, 0, -1f / 142);
    } else if (x < 216) {
      feedback.play("click");
      if (y < 542) {
        lamp = !lamp;
        if (lamp) feedback.play("high");
      } else {
        legs.target = 1 - legs.target;
        feedback.play("slide");
      }
    } else if (cover.target == 0 || y < 462) {
      cover.target = 1 - cover.target;
      feedback.play("slide");
    } else fire();
  }

  private void fire() {
    button.target = 1;
    button.speed = 15;
    lever.target = 1;
    legs.target = 0;
    if (boost < .5f) boost = LOOP;
    feedback.play("rumble");
    hum = .8f;
  }

  @Override
  void drag(float x, float y) {
    if (steering && height > 0) steer.target = max(-STEER, min(STEER, touchX + x));
  }

  @Override
  void release(boolean cancel) {
    steering = false;
    button.target = 0;
  }

  @Override
  void advance(float dt) {
    lever.advance(dt, 9, .85f);
    cover.advance(dt, 13, .5f);
    button.advance(dt, 25, .6f);
    legs.advance(dt, 9, .7f);
    // Glide back over the pad on the way down.
    if (height < .22f && lever.value < .22f && !steering) steer.target = 0;
    steer.advance(dt, 8, .75f);
    hop = max(0, hop - dt * 1.6f);
    dust = max(0, dust - dt * 1.1f);
    // Let the loop start once the rocket is clear of the ground.
    if (height > CRUISE) boost = max(0, boost - dt);
    fly(dt);
    float target = height == 0 && lever.value < .03f ? 0 : .3f + .4f * lever.value + 1.2f * climb;
    target = max(0, min(1, target + (boost > 0 ? .5f : 0)));
    burn += (target - burn) * (1 - (float) exp(-9 * dt));
    if (burn < .01f && target == 0) burn = 0;
    flicker = (flicker + dt) % 60;
    hum = max(0, hum - dt);
    if (hum == 0 && climb > .06f) {
      hum = .8f;
      feedback.play("rumble");
    }
  }

  private void fly(float dt) {
    if (height == 0 && lever.value < .06f) return;
    float before = height;
    climb += dt * (5.5f * (lever.value - height) - 3.6f * climb);
    height = min(1, height + dt * climb);
    if (before == 0 && height > 0) dust = 1;
    if (height < .3f && climb < -.02f) legs.target = 1;
    if (height <= 0 || (height < .012f && lever.target < .06f)) {
      height = climb = 0;
      if (before > 0) {
        dust = 1;
        friend = (friend + 1) % 4;
        hop = 1;
        feedback.play("knock");
      }
    }
    // Once in space the stars keep streaming past.
    drift += dt * (620 * climb + 70 * height + 420 * min(1, boost));
  }

  @Override
  boolean moving() {
    return height > 0
        || burn + dust + hop > 0
        || lever.moving()
        || cover.moving()
        || button.moving()
        || legs.moving()
        || steer.moving();
  }
}
