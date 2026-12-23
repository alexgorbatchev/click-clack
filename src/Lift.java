package com.alexgorbatchev.clickclack;

import static java.lang.Math.*;

import java.util.ArrayList;

// Four floors and one cabin. Whoever rides gets off where it stops, and whoever waits there gets
// on.
final class Lift extends Mechanisms {
  static final float SHAFT_X = 87, ROOM_X = 220, BUTTON_X = 340, TOP = 152, STOREY = 140;
  static final int FLOORS = 4, EMPTY = -1;
  private static final float WALK = .85f, FASTEST = 1.3f;

  // Floors count down from the top, like the buttons.
  final int[] rooms = {1, 2, 3, EMPTY};
  final ArrayList<Integer> calls = new ArrayList<>();
  final Spring door = new Spring(1), bell = new Spring(0);
  final Spring[] caps = {new Spring(0), new Spring(0), new Spring(0), new Spring(0)};
  final float[] hop = new float[4];
  int rider;
  float at = FLOORS - 1, speed, walk;
  private float aim, offset;
  private boolean touched, held, arrived;

  Lift(Feedback feedback) {
    super(feedback);
  }

  static float floorY(float floor) {
    return TOP + STOREY * floor;
  }

  static int floorAt(float y) {
    return max(0, min(FLOORS - 1, round((y - TOP) / STOREY)));
  }

  @Override
  void press(float x, float y) {
    int floor = floorAt(y);
    if (y < 84) {
      ding();
    } else if (x > 288) {
      caps[floor].target = 1;
      caps[floor].speed = 16;
      call(floor);
    } else if (x > 154) {
      cheer(rooms[floor]);
    } else if (abs(y - floorY(at)) < 74) {
      touched = true;
      offset = y - floorY(at);
    } else call(floor);
  }

  private void cheer(int friend) {
    if (friend == EMPTY) feedback.play("knock");
    else {
      hop[friend] = 1;
      feedback.play("pop");
    }
  }

  private void ding() {
    bell.speed = 420;
    feedback.play("bell");
  }

  void call(int floor) {
    feedback.play("click");
    if (!calls.contains(floor)) calls.add(floor);
  }

  @Override
  void drag(float x, float y) {
    // Nobody is carried off while stepping through the door.
    if (!touched || walk > 0) return;
    if (!held) {
      held = true;
      arrived = false;
      calls.clear();
      door.target = 0;
      feedback.play("slide");
    }
    aim = max(0, min(FLOORS - 1, (y - offset - TOP) / STOREY));
  }

  @Override
  void release(boolean cancel) {
    for (Spring cap : caps) cap.target = 0;
    if (held) calls.add(0, round(at));
    else if (touched && !moved && !cancel) {
      cheer(rider);
      if (calls.isEmpty() && walk == 0 && !arrived) {
        door.target = 1 - door.target;
        feedback.play("slide");
      }
    }
    touched = held = false;
  }

  @Override
  void advance(float dt) {
    door.advance(dt, 9, .9f);
    bell.advance(dt, 17, .16f);
    for (Spring cap : caps) cap.advance(dt, 28, .6f);
    for (int i = 0; i < hop.length; i++) hop[i] = max(0, hop[i] - dt * 1.7f);
    if (walk > 0) {
      walk = min(1, walk + dt / WALK);
      if (walk == 1) {
        int floor = round(at), leaving = rider;
        rider = rooms[floor];
        rooms[floor] = leaving;
        walk = 0;
      }
    } else if (held) {
      travel((aim - at) * (1 - (float) exp(-18 * dt)));
    } else if (arrived) {
      if (door.value > .9f) {
        arrived = false;
        if (rider != EMPTY || rooms[round(at)] != EMPTY) walk = Float.MIN_NORMAL;
      }
    } else if (!calls.isEmpty()) ride(dt, calls.get(0));
  }

  private void ride(float dt, int floor) {
    float left = floor - at;
    if (left == 0) {
      arrive();
    } else if (door.value > .03f) {
      if (door.target == 1) feedback.play("slide");
      door.target = 0;
    } else {
      // Ease off in time to stop level with the floor.
      float limit = min(FASTEST, (float) sqrt(3.4f * abs(left)) + .04f);
      speed = min(limit, speed + 2.4f * dt);
      if (speed * dt < abs(left)) travel(copySign(speed * dt, left));
      else {
        at = floor;
        arrive();
      }
    }
  }

  private void travel(float distance) {
    float before = at;
    at += distance;
    if (floor(at * 4) != floor(before * 4)) feedback.play("ratchet");
  }

  private void arrive() {
    speed = 0;
    calls.remove(0);
    arrived = true;
    if (door.target == 0) feedback.play("slide");
    door.target = 1;
    ding();
    if (rider != EMPTY) hop[rider] = 1;
  }

  @Override
  boolean moving() {
    if (walk > 0 || arrived || !calls.isEmpty() || (held && abs(aim - at) > .001f)) return true;
    if (door.moving() || bell.moving()) return true;
    for (Spring cap : caps) if (cap.moving()) return true;
    for (float h : hop) if (h > 0) return true;
    return false;
  }
}
