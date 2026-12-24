package com.alexgorbatchev.clickclack;

import static java.lang.Math.*;

// The throttle sets the height, so the rocket always does what the lever does. The guarded button
// is the shortcut: it throws the lever itself and loops the rocket through space. The other four
// buttons play with whatever is in the sky.
final class Rocket extends Mechanisms {
  static final float X = 200, CRUISE = .16f, STEER = 105;
  static final int HORN = 0, ARM = 1, BURST = 2, BALLS = 3;
  private static final float LOOP = 2.3f;

  final Spring lever = new Spring(0), cover = new Spring(0), button = new Spring(0);
  final Spring legs = new Spring(1), steer = new Spring(0);
  // The horn, the robot arm, the fireworks and the balls.
  final Spring[] plays = {new Spring(0), new Spring(0), new Spring(0), new Spring(0)};
  final Space space;
  boolean lamp;
  int friend;
  float height, climb, burn, boost, drift, dust, hop, toot, flicker;
  private float hum, touchX, trailX, trailY;
  private boolean steering;

  Rocket(Feedback feedback) {
    super(feedback);
    space = new Space(this);
  }

  float x() {
    return X + steer.value;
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
      if (space.touch(x, y)) return;
      if (abs(x - x()) < 74 && abs(y - y()) < 125) {
        hop = 1;
        feedback.play("pop");
      } else {
        space.twinkle(x, y);
        space.sing();
      }
      steering = true;
      touchX = steer.value - x;
      trailX = x;
      trailY = y;
    } else if (x < 122) {
      grab(lever, 0, -1f / 142);
    } else if (y < 530) {
      if (x < 188) {
        lamp = !lamp;
        feedback.play(lamp ? "high" : "click");
      } else if (x < 248) {
        legs.target = 1 - legs.target;
        feedback.play("slide");
      } else play(x < 308 ? HORN : ARM);
    } else if (x < 256) {
      play(x < 194 ? BURST : BALLS);
    } else if (cover.target == 0 || y < 545) {
      cover.target = 1 - cover.target;
      feedback.play("slide");
    } else fire();
  }

  private void play(int button) {
    plays[button].target = 1;
    plays[button].speed = 15;
    if (button == HORN) {
      toot = hop = 1;
      feedback.play("horn");
      space.startle();
    }
    if (button == ARM) space.reach();
    if (button == BURST) space.fireworks();
    if (button == BALLS) space.spill();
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
    if (!steering) return;
    if (height > 0) steer.target = max(-STEER, min(STEER, touchX + x));
    if (y < 412 && hypot(x - trailX, y - trailY) > 34) {
      space.twinkle(x, y);
      trailX = x;
      trailY = y;
    }
  }

  @Override
  void release(boolean cancel) {
    steering = false;
    button.target = 0;
    for (Spring b : plays) b.target = 0;
  }

  @Override
  void advance(float dt) {
    lever.advance(dt, 9, .85f);
    cover.advance(dt, 13, .5f);
    button.advance(dt, 25, .6f);
    legs.advance(dt, 9, .7f);
    for (Spring b : plays) b.advance(dt, 25, .6f);
    toot = max(0, toot - dt * 1.2f);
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
    space.advance(dt);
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
    for (Spring b : plays) if (b.moving()) return true;
    return height > 0
        || burn + dust + hop + toot > 0
        || space.moving()
        || lever.moving()
        || cover.moving()
        || button.moving()
        || legs.moving()
        || steer.moving();
  }
}
