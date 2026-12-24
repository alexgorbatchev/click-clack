package com.alexgorbatchev.clickclack;

import static java.lang.Math.*;

import java.util.ArrayList;
import java.util.Random;

// Everything around the rocket that answers a touch: saucers, planets, glowing balls and fireworks.
final class Space {
  static final int CAP = 12;
  static final float FLOOR = 398;
  // Each planet's place across the sky, its size, how fast it passes and where it starts.
  static final float[] WORLD_X = {112, 311, 296}, WORLD_R = {34, 40, 27};
  static final float[] WORLD_PACE = {.3f, .16f, .42f}, WORLD_AT = {210, 330, 620};
  private static final float[] HOME_X = {76, 326}, HOME_Y = {84, 196};
  private static final String[] NOTES = {"low", "mid", "high"};

  static final class Saucer {
    float x, y, awayX, awayY, spin, hop, wait;
    boolean held;
  }

  static final class Glow {
    int color;
    float x, y, vx, vy, left = 14, wait;
  }

  // Counts up from below zero while it waits its turn.
  static final class Burst {
    float x, y, at;
    int color;
  }

  static final class Twinkle {
    float x, y, left = 1;
  }

  final Saucer[] saucers = {new Saucer(), new Saucer()};
  final Mechanisms.Spring[] worlds = {
    new Mechanisms.Spring(0), new Mechanisms.Spring(0), new Mechanisms.Spring(0)
  };
  final ArrayList<Glow> balls = new ArrayList<>();
  final ArrayList<Burst> bursts = new ArrayList<>();
  final ArrayList<Twinkle> twinkles = new ArrayList<>();
  // The robot arm's own clock, its direction and its length.
  float grab = -1, aim, length;
  private int prey, note, color;
  private float roam;
  private final Rocket ship;
  private final Random random = new Random(11);

  Space(Rocket ship) {
    this.ship = ship;
    place();
  }

  // How much of space shows behind the rocket.
  float depth() {
    return Mechanisms.clamp(ship.height * 3 - .6f);
  }

  float worldY(int i) {
    return (ship.drift * WORLD_PACE[i] + WORLD_AT[i]) % 900 - 100;
  }

  private void place() {
    for (int i = 0; i < 2; i++) {
      Saucer s = saucers[i];
      s.x = HOME_X[i] + s.awayX + 26 * (float) sin(roam * (.7f + .2f * i));
      s.y = HOME_Y[i] + s.awayY + 18 * (float) sin(roam * (1.1f - .2f * i));
    }
  }

  // Whether the touch met something that is not the rocket itself.
  boolean touch(float x, float y) {
    for (Glow b : balls) {
      if (hypot(x - b.x, y - b.y) > 30) continue;
      b.vx = (b.x - x) * 6 + random.nextFloat() * 120 - 60;
      b.vy = -330;
      sing();
      return true;
    }
    for (Saucer s : saucers) {
      if (hypot(x - s.x, y - s.y) > 48) continue;
      poke(s);
      drop(s.x, s.y + 24, random.nextFloat() * 160 - 80, 60);
      return true;
    }
    for (int i = 0; i < worlds.length && depth() > .4f; i++) {
      if (hypot(x - WORLD_X[i], y - worldY(i)) > WORLD_R[i] + 14) continue;
      wobble(i);
      return true;
    }
    return false;
  }

  void twinkle(float x, float y) {
    if (twinkles.size() > 16) twinkles.remove(0);
    Twinkle t = new Twinkle();
    t.x = x;
    t.y = y;
    twinkles.add(t);
  }

  void sing() {
    note = (note + 1) % 3;
    ship.feedback.play(NOTES[note]);
  }

  private void poke(Saucer s) {
    if (s.wait > 0) return;
    s.wait = .4f;
    s.spin = s.hop = 1;
    ship.feedback.play("beep");
  }

  private void wobble(int i) {
    if (abs(worlds[i].speed) > 6) return;
    worlds[i].speed = 14;
    ship.feedback.play("boing");
  }

  private void drop(float x, float y, float vx, float vy) {
    if (balls.size() >= CAP) balls.remove(0);
    Glow b = new Glow();
    b.color = color;
    color = (color + 1) % 4;
    b.x = x;
    b.y = y;
    b.vx = vx;
    b.vy = vy;
    balls.add(b);
  }

  void spill() {
    float x = ship.x(), y = ship.y();
    drop(x - 66, y, -170 - 80 * random.nextFloat(), -120);
    drop(x + 66, y, 170 + 80 * random.nextFloat(), -120);
    drop(x, y - 122, random.nextFloat() * 120 - 60, -210);
    ship.feedback.play("pop");
  }

  void fireworks() {
    for (int i = 0; i < 4; i++) {
      if (bursts.size() > 11) bursts.remove(0);
      Burst b = new Burst();
      b.x = 45 + 310 * random.nextFloat();
      b.y = 45 + 200 * random.nextFloat();
      b.at = -.17f * i;
      b.color = (color + i) % 4;
      bursts.add(b);
    }
    color = (color + 1) % 4;
  }

  // The horn makes everybody jump.
  void startle() {
    for (Saucer s : saucers) s.hop = 1;
    if (depth() > .4f) for (Mechanisms.Spring w : worlds) w.speed = 9;
  }

  void reach() {
    if (grab >= 0) return;
    float x = ship.x(), y = ship.y();
    prey =
        hypot(saucers[0].x - x, saucers[0].y - y) < hypot(saucers[1].x - x, saucers[1].y - y)
            ? 0
            : 1;
    grab = 0;
    ship.feedback.play("slide");
  }

  // Out to the saucer, back with it, a wave, and then a throw.
  private void arm(float dt) {
    Saucer s = saucers[prey];
    float x = ship.x(), y = ship.y() + 20, before = grab;
    grab += dt;
    float far = (float) hypot(s.x - x, s.y - y);
    if (grab < .5f) {
      aim = (float) atan2(s.y - y, s.x - x);
      length = max(0, far - 26) * grab * 2;
    } else if (grab < 2) {
      if (before < .5f) {
        s.held = true;
        s.hop = 1;
        ship.feedback.play("click");
      }
      length += (104 - length) * (1 - (float) exp(-7 * dt));
      float turn = grab < 1 ? 0 : .5f * (float) sin((grab - 1) * 12);
      hold(s, x, y, aim + turn);
    } else {
      if (s.held) {
        s.held = false;
        s.wait = 0;
        poke(s);
      }
      length = max(0, length - dt * 320);
      if (length == 0) grab = -1;
    }
  }

  private void hold(Saucer s, float x, float y, float angle) {
    s.awayX += x + (length + 26) * (float) cos(angle) - s.x;
    s.awayY += y + (length + 26) * (float) sin(angle) - s.y;
  }

  // Where the arm points now, waving while it holds somebody.
  float armAngle() {
    return aim + (grab > 1 && grab < 2 ? .5f * (float) sin((grab - 1) * 12) : 0);
  }

  void advance(float dt) {
    if (ship.height > 0) roam = (roam + dt) % 6283;
    for (Saucer s : saucers) {
      s.spin = max(0, s.spin - dt * 1.3f);
      s.hop = max(0, s.hop - dt * 1.5f);
      s.wait = max(0, s.wait - dt);
      if (s.held) continue;
      float home = (float) exp(-2.4f * dt);
      s.awayX = abs(s.awayX) < .1f ? 0 : s.awayX * home;
      s.awayY = abs(s.awayY) < .1f ? 0 : s.awayY * home;
    }
    place();
    if (grab >= 0) {
      arm(dt);
      place();
    }
    for (Mechanisms.Spring w : worlds) w.advance(dt, 13, .16f);
    twinkles.removeIf(t -> (t.left -= dt * 1.8f) <= 0);
    for (Burst b : bursts) {
      float before = b.at;
      b.at += dt;
      if (before <= 0 && b.at > 0) blast(b);
    }
    bursts.removeIf(b -> b.at > 1.3f);
    for (Glow b : balls) fly(b, dt);
    balls.removeIf(b -> b.left <= 0);
  }

  private void blast(Burst b) {
    ship.feedback.play("boom");
    for (Saucer s : saucers) if (hypot(s.x - b.x, s.y - b.y) < 90) poke(s);
    for (Glow g : balls) {
      float dx = g.x - b.x, dy = g.y - b.y, away = max(20, (float) hypot(dx, dy));
      if (away > 130) continue;
      g.vx += dx / away * 260;
      g.vy += dy / away * 260;
    }
  }

  private void fly(Glow b, float dt) {
    float depth = depth();
    b.left -= dt;
    b.wait = max(0, b.wait - dt);
    b.vy += dt * 620 * (1 - depth);
    float speed = (float) hypot(b.vx, b.vy), most = 520;
    if (speed > most) {
      b.vx *= most / speed;
      b.vy *= most / speed;
    }
    b.x += dt * b.vx;
    b.y += dt * b.vy;
    if (b.x < 16 || b.x > 384) {
      b.x = b.x < 16 ? 16 : 384;
      b.vx = -b.vx;
    }
    if (b.y < 16) {
      b.y = 16;
      b.vy = abs(b.vy);
    }
    if (b.y > FLOOR) {
      b.y = FLOOR;
      // Balls keep their speed in space and settle on the ground.
      float back = .72f + .28f * depth;
      if (b.vy > 90) ship.feedback.play("tap");
      b.vy = b.vy < 40 && depth < .5f ? 0 : -abs(b.vy) * back;
      b.vx *= depth < .5f ? .9f : 1;
    }
    bounce(b, ship.x(), ship.y() - 42, 48);
    bounce(b, ship.x(), ship.y() + 42, 54);
    for (Saucer s : saucers) if (bounce(b, s.x, s.y, 42)) poke(s);
    for (int i = 0; i < worlds.length && depth > .5f; i++)
      if (bounce(b, WORLD_X[i], worldY(i), WORLD_R[i] + 10)) wobble(i);
  }

  private boolean bounce(Glow b, float x, float y, float r) {
    float dx = b.x - x, dy = b.y - y, away = (float) hypot(dx, dy);
    if (away >= r || away < .01f) return false;
    dx /= away;
    dy /= away;
    b.x = x + dx * r;
    b.y = y + dy * r;
    float into = -(b.vx * dx + b.vy * dy);
    if (into <= 0) return false;
    b.vx += 1.8f * into * dx;
    b.vy += 1.8f * into * dy;
    if (into < 60 || b.wait > 0) return false;
    b.wait = .25f;
    ship.feedback.play("tap");
    return true;
  }

  boolean moving() {
    if (grab >= 0 || !balls.isEmpty() || !bursts.isEmpty() || !twinkles.isEmpty()) return true;
    for (Saucer s : saucers)
      if (s.spin + s.hop + s.wait + abs(s.awayX) + abs(s.awayY) > 0) return true;
    for (Mechanisms.Spring w : worlds) if (w.moving()) return true;
    return false;
  }
}
