package com.alexgorbatchev.clickclack;

import static java.lang.Math.*;

import java.util.ArrayList;
import java.util.Random;

// A wall of gadgets that all work by finger, and that set each other off through the balls.
final class Wall extends Mechanisms {
  static final int CAP = 12, DOMINOES = 6;
  static final float RADIUS = 12, GRAVITY = 760;
  static final float[] BUMP_X = {150, 235, 318}, BUMP_Y = {120, 92, 130};
  static final float BUMP_R = 26, SEE_X = 215, SEE_Y = 215, SEE_HALF = 82;
  static final float FAN_X = 352, FAN_Y = 440, BELL_X = 280, BELL_Y = 446;
  static final float SHELF_X = 78, SHELF_Y = 464, SHELF_TILT = 6;
  static final float TRAP_LEFT = 196, TRAP_RIGHT = 296, TRAP_Y = 550;
  static final float STAR_X = 344, STAR_Y = 606, FACE_X = 128, FACE_Y = 545;
  static final float CANNON_X = 43, MUZZLE = 560;
  static final String[] NOTES = {"low", "mid", "high"};

  // Fixed wood and metal as x, y, x, y, half thickness.
  private static final float[][] SOLID = {
    {72, 158, 72, 594, 5},
    {80, 292, 172, 292, 6},
    {172, 292, 172, 356, 6},
    {80, 356, 172, 356, 6},
    {294, 306, 386, 306, 6},
    {294, 306, 294, 376, 6},
    {294, 376, 386, 376, 6},
    {SHELF_X, SHELF_Y, 262, SHELF_Y + 19.3f, 5},
    {386, 528, 300, 548, 5},
    {189, 524, 189, 550, 5},
    {300, 548, 300, 590, 5},
  };

  static final class Ball {
    final int color;
    float x, y, vx, vy, rotation, idle;
    // Past the flap at the top of the lane, which only opens one way.
    boolean out;

    Ball(int color, float x, float y) {
      this.color = color;
      this.x = x;
      this.y = y;
    }
  }

  // A puff of smoke, or a ring of light where something happened.
  static final class Spark {
    float x, y, left = 1;
    boolean smoke;
  }

  final ArrayList<Ball> balls = new ArrayList<>();
  final ArrayList<Spark> sparks = new ArrayList<>();
  final Spring tilt = new Spring(-1), recoil = new Spring(0), bell = new Spring(0);
  final Spring toast = new Spring(0), jack = new Spring(0), trap = new Spring(0);
  final Spring star = new Spring(0);
  final float[] bump = new float[3], fallen = new float[DOMINOES], falling = new float[DOMINOES];
  int friend = 2, guest;
  float fan, spin, hop, flap, wave = -1;
  private final Random random = new Random(29);
  private int color;
  private float toastWait, jackWait, trapWait, standWait, tiltWait, bellWait, quiet, reload;
  private float dropX, dropY;
  private boolean firing, dropping;

  Wall(Feedback feedback) {
    super(feedback);
  }

  @Override
  void press(float x, float y) {
    if (hypot(x - STAR_X, y - STAR_Y) < 52) {
      star.target = 1;
      star.speed = 15;
      wave = 0;
      feedback.play("chime");
    } else if (x < 76 && y > 470) {
      firing = true;
      fire();
    } else if (y > 502 && y < 588 && x < 184) {
      cheer();
      feedback.play("pop");
    } else if (y > 512 && x > 184 && x < 300) {
      openTrap();
    } else if (hypot(x - FAN_X, y - FAN_Y) < 50) {
      blow();
    } else if (y > 280 && y < 372 && x > 74 && x < 184) {
      pushToast();
    } else if (y > 262 && y < 388 && x > 284) {
      popJack();
    } else if (y > 404 && y < 486 && x < 256) {
      topple(max(0, min(DOMINOES - 1, round((x - 104) / 26))));
    } else if (y > 410 && y < 490) {
      ring();
    } else if (abs(x - SEE_X) < 92 && abs(y - SEE_Y) < 38) {
      flip(-signum(tilt.target));
    } else {
      for (int i = 0; i < 3; i++) {
        if (hypot(x - BUMP_X[i], y - BUMP_Y[i]) < 38) {
          thump(i);
          return;
        }
      }
      dropping = true;
      drop(x, y);
    }
  }

  // Bare wood gives balls too, so no touch is ever wasted.
  private void drop(float x, float y) {
    dropX = x;
    dropY = y;
    Ball b = add(x, y);
    b.vx = random.nextFloat() * 80 - 40;
    b.out = x > 76;
    feedback.play("pop");
  }

  @Override
  void drag(float x, float y) {
    if (dropping && x > 0 && x < 400 && y > 0 && y < 640 && hypot(x - dropX, y - dropY) > 62)
      drop(x, y);
  }

  @Override
  void release(boolean cancel) {
    firing = dropping = false;
    star.target = 0;
  }

  private Ball add(float x, float y) {
    if (balls.size() >= CAP) {
      Ball old = balls.remove(0);
      spark(old.x, old.y, true);
    }
    Ball ball = new Ball(color, x, y);
    color = (color + 1) % 4;
    balls.add(ball);
    return ball;
  }

  private void spark(float x, float y, boolean smoke) {
    if (sparks.size() > 14) sparks.remove(0);
    Spark s = new Spark();
    s.x = x;
    s.y = y;
    s.smoke = smoke;
    sparks.add(s);
  }

  void fire() {
    reload = .34f;
    recoil.speed = 16;
    add(CANNON_X, MUZZLE).vy = -(945 + 150 * random.nextFloat());
    spark(CANNON_X, MUZZLE - 14, true);
    feedback.play("boom");
  }

  void flip(float side) {
    if (tilt.target == side) return;
    tilt.target = side;
    tiltWait = .45f;
    feedback.play("slide");
  }

  void thump(int i) {
    bump[i] = 1;
    feedback.play(NOTES[i]);
    for (Ball b : balls) {
      if (hypot(b.x - BUMP_X[i], b.y - BUMP_Y[i]) < BUMP_R + 40) kick(b, i);
    }
  }

  private void kick(Ball b, int i) {
    float dx = b.x - BUMP_X[i], dy = b.y - BUMP_Y[i], away = max(1, (float) hypot(dx, dy));
    b.vx = dx / away * 400;
    b.vy = dy / away * 400;
  }

  void pushToast() {
    if (toastWait > 0) return;
    toastWait = 1.1f;
    toast.target = 1;
    toast.speed = 26;
    feedback.play("boing");
    throwUp(74, 186, 292, 70, 230);
  }

  void popJack() {
    if (jackWait > 0) return;
    jackWait = 1.5f;
    if (jack.value < .1f) friend = (friend + 1) % 4;
    jack.target = 1;
    jack.speed = 22;
    feedback.play("boing");
    throwUp(280, 386, 306, -80, -250);
  }

  private void throwUp(float left, float right, float top, float slow, float fast) {
    for (Ball b : balls) {
      if (b.x < left || b.x > right || b.y > top || b.y < top - 46) continue;
      b.vy = -430 - 160 * random.nextFloat();
      b.vx = slow + (fast - slow) * random.nextFloat();
    }
  }

  void blow() {
    if (fan < .5f) feedback.play("whirr");
    fan = 3.2f;
  }

  void ring() {
    bellWait = .3f;
    bell.speed = 640;
    feedback.play("bell");
    cheer();
  }

  void cheer() {
    if (hop == 0) guest = (guest + 1) % 4;
    hop = 1;
  }

  // Tapping a fallen row stands it up again.
  void topple(int first) {
    if (fallen[first] > .9f) {
      standWait = .01f;
      return;
    }
    if (falling[first] == 0) {
      falling[first] = 1.4f;
      feedback.play("click");
    }
  }

  void openTrap() {
    if (trapWait > 0) return;
    trapWait = .9f;
    trap.target = 1;
    feedback.play("slide");
  }

  @Override
  void advance(float dt) {
    tilt.advance(dt, 15, .5f);
    recoil.advance(dt, 24, .4f);
    bell.advance(dt, 16, .18f);
    toast.advance(dt, 17, .36f);
    jack.advance(dt, 15, .22f);
    trap.advance(dt, 17, .6f);
    star.advance(dt, 25, .6f);
    for (int i = 0; i < 3; i++) bump[i] = max(0, bump[i] - dt * 3);
    hop = max(0, hop - dt * 1.4f);
    quiet = max(0, quiet - dt);
    flap = max(0, flap - dt * 2.5f);
    tiltWait = max(0, tiltWait - dt);
    bellWait = max(0, bellWait - dt);
    reload = max(0, reload - dt);
    if (firing && reload == 0) fire();
    if (toastWait > 0 && (toastWait = max(0, toastWait - dt)) < .4f) toast.target = 0;
    if (jackWait > 0 && (jackWait = max(0, jackWait - dt)) < .5f) jack.target = 0;
    if (trapWait > 0 && (trapWait = max(0, trapWait - dt)) < .25f) trap.target = 0;
    fan = max(0, fan - dt);
    spin += dt * 900 * min(1, fan);
    spin %= 360;
    sparks.removeIf(s -> (s.left -= dt * 2.2f) <= 0);
    dominoes(dt);
    if (wave >= 0) wave(dt);
    int waiting = 0;
    boolean late = false;
    for (int i = balls.size() - 1; i >= 0; i--) {
      Ball b = balls.get(i);
      if (!roll(b, dt)) {
        balls.remove(i);
        recoil.speed += 5;
        continue;
      }
      if (b.y > 500 && b.y < TRAP_Y && b.x > TRAP_LEFT - 8 && b.idle > .2f) {
        waiting++;
        late |= b.idle > 2.5f;
      }
    }
    if (waiting >= 4 || late) openTrap();
    collide();
  }

  // The big star sets everything off, one gadget after the next.
  private void wave(float dt) {
    int before = (int) (wave / .13f);
    wave += dt;
    int now = (int) (wave / .13f);
    if (now == before && wave > dt) return;
    if (now == 0 || now == 3 || now == 6) fire();
    if (now == 1) flip(-signum(tilt.target));
    if (now >= 2 && now <= 4) thump(now - 2);
    if (now == 5) popJack();
    if (now == 7) pushToast();
    if (now == 8) blow();
    if (now == 9) topple(0);
    if (now == 10) openTrap();
    if (now > 10) wave = -1;
  }

  private void dominoes(float dt) {
    boolean down = true, still = true;
    for (int i = 0; i < DOMINOES; i++) {
      if (falling[i] > 0) {
        still = false;
        float before = fallen[i];
        falling[i] += dt * 30 * (.25f + fallen[i]);
        fallen[i] = min(1, fallen[i] + dt * falling[i]);
        if (before < .3f && fallen[i] >= .3f) {
          if (i == DOMINOES - 1) ring();
          else topple(i + 1);
        }
        if (fallen[i] == 1) falling[i] = 0;
      }
      down &= fallen[i] == 0;
    }
    if (down) {
      standWait = 0;
      return;
    }
    if (!still) {
      standWait = 1.8f;
      return;
    }
    if (standWait > 0) {
      standWait = max(0, standWait - dt);
      if (standWait == 0) feedback.play("ratchet");
      return;
    }
    // Stand up from the far end, so nobody is lifted through a neighbour.
    for (int i = DOMINOES - 1; i >= 0; i--) {
      if (fallen[i] == 0) continue;
      fallen[i] = max(0, fallen[i] - dt * 7);
      break;
    }
  }

  float angle() {
    return 15 * tilt.value;
  }

  private boolean roll(Ball b, float dt) {
    if (fan > 0 && b.y > 392 && b.y < 486 && b.x < 330)
      b.vx -= dt * 1500 * min(1, fan) * (.4f + .6f * b.x / 330);
    b.vy += dt * GRAVITY;
    float speed = (float) hypot(b.vx, b.vy);
    if (speed > 1200) {
      b.vx *= 1200 / speed;
      b.vy *= 1200 / speed;
    }
    b.x += dt * b.vx;
    b.y += dt * b.vy;
    b.rotation += dt * b.vx * 4.8f;
    for (float[] s : SOLID) hit(b, s[0], s[1], s[2], s[3], s[4]);
    if (b.out) hit(b, 72, 158, 78, 18, 2);
    else if (b.x > 92) {
      b.out = true;
      flap = 1;
    }
    edges(b);
    if (trap.value < .3f) hit(b, TRAP_LEFT, TRAP_Y, TRAP_RIGHT, TRAP_Y, 5);
    seesaw(b);
    for (int i = 0; i < 3; i++) {
      if (hypot(b.x - BUMP_X[i], b.y - BUMP_Y[i]) < BUMP_R + RADIUS) {
        kick(b, i);
        if (bump[i] < .7f) thump(i);
      }
    }
    if (hit(b, FAN_X, FAN_Y, FAN_X, FAN_Y, 34) > 0 && fan < 1) blow();
    if (hypot(b.x - BELL_X, b.y - BELL_Y) < 30 && bellWait == 0) ring();
    if (b.y > 420 && b.y < 480 && b.x > 92 && b.x < 246) {
      int near = round((b.x - 104) / 26);
      if (fallen[near] == 0 && hypot(b.vx, b.vy) > 30) topple(near);
    }
    if (b.y > 268 && b.y < 292 && b.x > 78 && b.x < 176) pushToast();
    if (b.y > 282 && b.y < 306 && b.x > 290) popJack();
    // Anything that settles gets a nudge, except on the trapdoor, which opens by itself.
    b.idle = hypot(b.vx, b.vy) < 26 ? b.idle + dt : 0;
    boolean pocket = b.y > 500 && b.x > 184 && b.x < 306 && trap.value < .3f;
    if (b.idle > .8f && !pocket) {
      b.vx = random.nextFloat() * 260 - 130;
      b.vy = -190;
      b.idle = 0;
    }
    if (b.x < 68 && b.y > MUZZLE - 6 && b.vy > 0) return false;
    return b.x > 92 || b.y < 612;
  }

  // The rim and the floor hold even when a crowd of balls pushes against them.
  private void edges(Ball b) {
    float r = RADIUS;
    if (b.x < 18 + r) wall(b, 1, 0, 18 + r - b.x);
    if (b.x > 386 - r) wall(b, -1, 0, b.x - 386 + r);
    if (b.y < 20 + r) wall(b, 0, 1, 20 + r - b.y);
    // Neither the toaster nor the toy box has room for a ball inside.
    if (b.x > 76 && b.x < 172 && b.y > 292 && b.y < 356) b.y = 274;
    if (b.x > 294 && b.y > 306 && b.y < 376) b.y = 288;
    float dx = 88 - b.x, dy = 90 - b.y, away = (float) hypot(dx, dy);
    if (dx > 0 && dy > 0 && away > 70 - r) wall(b, dx / away, dy / away, away - 70 + r);
    // Slopes end at the cannon and at the trapdoor.
    float floor = b.x > 300 ? 548 - .2326f * (b.x - 300) : 592 + .2523f * (300 - b.x);
    float lean = b.x > 300 ? -.2265f : -.2446f, deep = (b.y + r + 5 - floor) * .97f;
    if (deep > 0) wall(b, lean, -.97f, deep);
  }

  private void wall(Ball b, float nx, float ny, float depth) {
    b.x += nx * depth;
    b.y += ny * depth;
    bounce(b, nx, ny, 0);
  }

  // Returns the speed of the impact.
  private float hit(Ball b, float x, float y, float u, float v, float thick) {
    float dx = u - x, dy = v - y, length = dx * dx + dy * dy;
    float at = length == 0 ? 0 : clamp(((b.x - x) * dx + (b.y - y) * dy) / length);
    float nx = b.x - x - at * dx, ny = b.y - y - at * dy, gap = (float) hypot(nx, ny);
    if (gap >= RADIUS + thick || gap < .001f) return 0;
    nx /= gap;
    ny /= gap;
    b.x += nx * (RADIUS + thick - gap);
    b.y += ny * (RADIUS + thick - gap);
    return bounce(b, nx, ny, 0);
  }

  private float bounce(Ball b, float nx, float ny, float push) {
    float into = push - (b.vx * nx + b.vy * ny);
    if (into <= 0) return 0;
    // The curve at the top of the lane turns a shot around without robbing it.
    float back = into > 60 && b.out ? 1.42f : 1;
    b.vx += nx * into * back;
    b.vy += ny * into * back;
    if (into > 170 && quiet == 0) {
      quiet = .07f;
      feedback.play("tap");
    }
    return into;
  }

  private void seesaw(Ball b) {
    double a = toRadians(angle());
    float cx = (float) cos(a), cy = (float) sin(a);
    float along = (b.x - SEE_X) * cx + (b.y - SEE_Y) * cy;
    float above = (b.x - SEE_X) * cy - (b.y - SEE_Y) * cx;
    if (abs(along) > SEE_HALF + 6 || abs(above) > RADIUS + 6) {
      return;
    }
    float side = above >= 0 ? 1 : -1, move = (RADIUS + 6 - abs(above)) * side;
    b.x += cy * move;
    b.y -= cx * move;
    float turning = (float) toRadians(15 * tilt.speed) * along;
    float into = bounce(b, cy * side, -cx * side, -side * turning);
    // A ball that lands on the raised end tips the plank over.
    if (side > 0 && into > 130 && along * tilt.value < -20 && tiltWait == 0) flip(signum(along));
  }

  private void collide() {
    for (int i = 0; i < balls.size(); i++) {
      Ball a = balls.get(i);
      for (int j = 0; j < i; j++) {
        Ball b = balls.get(j);
        float dx = a.x - b.x, dy = a.y - b.y, gap = (float) hypot(dx, dy);
        if (gap >= 2 * RADIUS || gap < .001f) continue;
        dx /= gap;
        dy /= gap;
        float push = RADIUS - gap / 2, meet = (b.vx - a.vx) * dx + (b.vy - a.vy) * dy;
        a.x += dx * push;
        a.y += dy * push;
        b.x -= dx * push;
        b.y -= dy * push;
        if (meet <= 0) continue;
        meet *= meet > 40 ? .68f : .5f;
        a.vx += dx * meet;
        a.vy += dy * meet;
        b.vx -= dx * meet;
        b.vy -= dy * meet;
      }
    }
  }

  @Override
  boolean moving() {
    if (!balls.isEmpty() || !sparks.isEmpty() || firing || wave >= 0 || fan + hop + flap > 0)
      return true;
    for (float b : bump) if (b > 0) return true;
    for (float f : fallen) if (f > 0) return true;
    return toastWait + jackWait + trapWait > 0
        || tilt.moving()
        || recoil.moving()
        || bell.moving()
        || toast.moving()
        || jack.moving()
        || trap.moving()
        || star.moving();
  }
}
