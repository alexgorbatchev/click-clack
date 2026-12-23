package com.alexgorbatchev.clickclack;

import static java.lang.Math.*;

final class Door extends Mechanisms {
  final Spring bolt = new Spring(1), key = new Spring(1), swing = new Spring(0);
  final Spring pull = new Spring(0);
  int friend;
  float shake, peek, startAngle;
  boolean revealed, dragging;

  Door(Feedback feedback) {
    super(feedback);
  }

  boolean locked() {
    return bolt.target > .04f || key.target > .04f;
  }

  @Override
  void press(float x, float y) {
    if (swing.value > 0 || swing.target > 0) {
      grabDoor();
    } else if (y < 300) {
      peek = .65f;
      feedback.play("knock");
    } else if (y < 446) {
      grab(bolt, 1f / 106, 0);
    } else if (x < 184) {
      grab(key, -1f / 90, 1f / 90);
    } else if (locked()) {
      shake = .5f;
      pull.speed = 20;
      feedback.play("rattle");
    } else {
      grabDoor();
    }
  }

  void grabDoor() {
    dragging = true;
    startAngle = swing.value;
    pull.target = 1;
  }

  @Override
  void drag(float x, float y) {
    if (!dragging) return;
    swing.set(clamp(startAngle + (x0 - x) / 235));
    if (swing.value > .55f) revealed = true;
  }

  @Override
  void release(boolean cancel) {
    if (!dragging) return;
    dragging = false;
    pull.target = 0;
    if (moved || cancel) swing.target = swing.value > .5f ? 1 : 0;
    else swing.target = 1 - swing.target;
    if (!cancel) feedback.play(swing.target == 1 ? "chime" : "knock");
    if (swing.value == 0 && swing.target == 0 && revealed) close();
  }

  void close() {
    if (revealed) friend = (friend + 1) % 4;
    revealed = false;
    peek = .42f;
    feedback.play("click");
  }

  @Override
  void advance(float dt) {
    shake = max(0, shake - dt);
    peek = max(0, peek - dt);
    bolt.advance(dt, 20, .68f);
    key.advance(dt, 18, .63f);
    pull.advance(dt, 25, .56f);
    // Let both pieces withdraw before the door can pass the keeper.
    if (dragging || bolt.value > .05f || key.value > .05f) return;
    float last = swing.value;
    swing.advance(dt, 4.95f, .66f);
    if (swing.value > .55f) revealed = true;
    if (swing.value >= 1 && swing.target == 1) swing.set(1);
    if (last > 0 && swing.value <= 0 && swing.target == 0) {
      swing.set(0);
      close();
    }
  }

  @Override
  boolean moving() {
    return shake + peek > 0
        || pull.moving()
        || key.moving()
        || bolt.moving()
        || (!dragging && swing.moving());
  }
}
