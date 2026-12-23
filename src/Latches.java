package com.alexgorbatchev.clickclack;

import static java.lang.Math.*;

// Four small doors, each with its own fastener. Undoing one lets its door pop ajar, and closing
// the door fastens it again.
final class Latches extends Mechanisms {
  static final int HOOK = 0, DIAL = 1, BUTTONS = 2, MAZE = 3, COUNT = 4;
  static final float[] X = {22, 214, 22, 214}, Y = {20, 20, 352, 352};
  static final float[] BUTTON_X = {44, 106, 75}, BUTTON_Y = {180, 180, 234};
  static final float DIAL_X = 75, DIAL_Y = 208, HALF_TURN = 180;
  static final float AJAR = .13f;
  private static final String[] NOTES = {"low", "mid", "high"};
  // The slot runs up, across and back down.
  private static final float LOW = 246, HIGH = 170, NEAR = 38, FAR = 112;
  private static final float RISE = LOW - HIGH, ACROSS = FAR - NEAR, SLOT = 2 * RISE + ACROSS;

  // One is fastened and zero is undone.
  final Spring[] latch = new Spring[COUNT], swing = new Spring[COUNT];
  final Spring[] caps = {new Spring(0), new Spring(0), new Spring(0)};
  final boolean[] down = new boolean[3];
  final int[] friend = {0, 1, 2, 3};
  final float[] hop = new float[COUNT], shake = new float[COUNT];
  float party, turned = 1;
  private final boolean[] seen = new boolean[COUNT];
  private int lock = -1, leaf = -1;
  private float start, lastX, lastY, gripX, gripY;
  private boolean celebrated;

  Latches(Feedback feedback) {
    super(feedback);
    for (int i = 0; i < COUNT; i++) {
      latch[i] = new Spring(1);
      swing[i] = new Spring(0);
    }
  }

  static float slotX(float at) {
    float along = (1 - at) * SLOT;
    return NEAR + max(0, min(ACROSS, along - RISE));
  }

  static float slotY(float at) {
    float along = (1 - at) * SLOT;
    return max(HIGH, max(LOW - along, LOW - (SLOT - along)));
  }

  float dialAngle() {
    return turned * HALF_TURN * latch[DIAL].value;
  }

  @Override
  void press(float x, float y) {
    int i = (x < 200 ? 0 : 1) + (y < 338 ? 0 : 2);
    float lx = x - X[i], ly = y - Y[i];
    lastX = lx;
    lastY = ly;
    if (swing[i].value > 0 || swing[i].target > 0) {
      leaf = i;
      start = swing[i].value;
    } else if (ly < 128) {
      hop[i] = 1;
      feedback.play("knock");
    } else if (i == BUTTONS) {
      int nearest = 0;
      for (int b = 1; b < 3; b++) if (reach(b, lx, ly) < reach(nearest, lx, ly)) nearest = b;
      push(nearest);
    } else if (i == HOOK) {
      lock = i;
      grab(latch[i], 0, 1f / 104);
    } else {
      lock = i;
      start = latch[i].value;
      gripX = lx - slotX(start);
      gripY = ly - slotY(start);
    }
  }

  private static double reach(int button, float x, float y) {
    return hypot(x - BUTTON_X[button], y - BUTTON_Y[button]);
  }

  private void push(int button) {
    down[button] = !down[button];
    caps[button].target = down[button] ? 1 : 0;
    caps[button].speed = 14;
    feedback.play("click");
    if (down[button]) feedback.play(NOTES[button]);
    latch[BUTTONS].target = down[0] && down[1] && down[2] ? 0 : 1;
  }

  @Override
  void drag(float x, float y) {
    if (leaf >= 0) {
      swing[leaf].set(clamp(start + (x0 - x) / 118));
      return;
    }
    if (lock < 0) return;
    float lx = x - X[lock], ly = y - Y[lock];
    if (lock == DIAL) turn(lx - DIAL_X, ly - DIAL_Y);
    else slide(lx - gripX, ly - gripY);
    lastX = lx;
    lastY = ly;
  }

  private void turn(float x, float y) {
    float fromX = lastX - DIAL_X, fromY = lastY - DIAL_Y;
    double angle = toDegrees(atan2(fromX * y - fromY * x, fromX * x + fromY * y));
    // A fingertip near the axle must not whip the knob round.
    float push = (float) (angle * min(1, hypot(x, y) / 24));
    Spring dial = latch[DIAL];
    // At half a turn the pointer looks the same from either side, so both ways lead to the star.
    if (dial.value > .99f && push != 0) turned = -signum(push);
    float before = dial.value, at = dialAngle() + push;
    if (at * turned < 0) at = 0;
    dial.set(clamp(abs(at) / HALF_TURN));
    if (floor(before * 9) != floor(dial.value * 9)) feedback.play("ratchet");
  }

  private void slide(float x, float y) {
    // Follow the slot from where the knob is. It cannot jump across the gap.
    Spring knob = latch[MAZE];
    float best = knob.value;
    double nearest = hypot(x - slotX(best), y - slotY(best));
    for (float side = -1; side <= 1; side += 2) {
      double closest = nearest;
      for (float at = knob.value; at >= 0 && at <= 1; at += side * .01f) {
        double gap = hypot(x - slotX(at), y - slotY(at));
        if (gap > closest + 14) break;
        closest = min(closest, gap);
        if (gap < nearest) {
          nearest = gap;
          best = at;
        }
      }
    }
    if (floor(best * 7) != floor(knob.value * 7)) feedback.play("ratchet");
    knob.set(best < .02f ? 0 : best > .98f ? 1 : best);
  }

  @Override
  void settle(Spring control) {
    control.target = moved ? round(control.value) : 1 - round(control.target);
    feedback.play("click");
  }

  @Override
  void release(boolean cancel) {
    if (leaf >= 0) {
      Spring door = swing[leaf];
      boolean open = door.value > .5f;
      door.target = moved || cancel ? (open ? 1 : 0) : open ? 0 : 1;
      if (!cancel) feedback.play(door.target == 1 ? "chime" : "slide");
      if (door.value == 0 && door.target == 0) shut(leaf);
    } else if (lock >= 0) {
      if (cancel) latch[lock].target = round(latch[lock].value);
      else if (lock != HOOK) settle(latch[lock]);
    }
    leaf = lock = -1;
  }

  private void shut(int i) {
    latch[i].target = 1;
    shake[i] = .3f;
    if (i == BUTTONS) {
      for (int b = 0; b < 3; b++) {
        down[b] = false;
        caps[b].target = 0;
      }
    }
    if (seen[i]) {
      // Hide and seek: trade places behind another closed door.
      for (int step = 1; step < COUNT; step++) {
        int j = (i + step) % COUNT;
        if (swing[j].value > 0) continue;
        int moving = friend[i];
        friend[i] = friend[j];
        friend[j] = moving;
        break;
      }
    }
    seen[i] = celebrated = false;
    feedback.play("knock");
  }

  @Override
  void advance(float dt) {
    party = max(0, party - dt * .7f);
    for (Spring cap : caps) cap.advance(dt, 28, .55f);
    boolean all = true;
    for (int i = 0; i < COUNT; i++) {
      hop[i] = max(0, hop[i] - dt * 1.5f);
      shake[i] = max(0, shake[i] - dt);
      latch[i].advance(dt, i == HOOK || i == BUTTONS ? 15 : 9, i == HOOK ? .5f : .8f);
      Spring door = swing[i];
      if (door.value == 0 && door.target == 0 && latch[i].target == 0 && latch[i].value < .04f) {
        door.target = AJAR;
        // The finger has done its job. Let the door have the next movement.
        if (lock == i) up(true);
        feedback.play("pop");
      }
      if (leaf != i) {
        float last = door.value;
        door.advance(dt, 7.5f, .62f);
        if (last > 0 && door.value <= 0) {
          door.value = 0;
          if (door.target == 0) {
            door.set(0);
            shut(i);
          }
        }
      }
      if (door.value > .55f && !seen[i]) {
        seen[i] = true;
        hop[i] = 1;
      }
      all &= door.value > .9f;
    }
    if (all && !celebrated) {
      celebrated = true;
      party = 1;
      for (int i = 0; i < COUNT; i++) hop[i] = 1;
      feedback.play("bell");
    }
  }

  @Override
  boolean moving() {
    if (party > 0) return true;
    for (Spring cap : caps) if (cap.moving()) return true;
    for (int i = 0; i < COUNT; i++) {
      if (hop[i] + shake[i] > 0 || latch[i].moving() || (leaf != i && swing[i].moving()))
        return true;
    }
    return false;
  }
}
