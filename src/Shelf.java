package com.alexgorbatchev.clickclack;

// Nine places for the toy buttons and the gear, measured from the corner of a toy: two rows
// below it on an upright screen, or two columns beside it on a wide one. The second line is one
// shorter and sits in the middle.
final class Shelf {
  static final int SLOTS = 9;
  private static final int LINE = 5;
  float size, stepX, stepY;
  private float middleX, middleY;
  private boolean upright;

  void below(float middle, float step) {
    set(true, 200, middle, 80, step, .72f);
  }

  void beside(float middle, float step) {
    set(false, middle, 338, step, 135, Math.min(1.1f, step / 112));
  }

  private void set(boolean upright, float x, float y, float stepX, float stepY, float size) {
    this.upright = upright;
    this.stepX = stepX;
    this.stepY = stepY;
    this.size = size;
    middleX = x;
    middleY = y;
  }

  // Steps from the middle of the slot's own line.
  private float along(int slot) {
    return slot < LINE ? slot - (LINE - 1) / 2f : slot - LINE - (SLOTS - LINE - 1) / 2f;
  }

  float x(int slot) {
    return middleX + stepX * (upright ? along(slot) : slot / LINE - .5f);
  }

  float y(int slot) {
    return middleY + stepY * (upright ? slot / LINE - .5f : along(slot));
  }

  int at(float x, float y) {
    for (int i = 0; i < SLOTS; i++) {
      if (Math.abs(x - x(i)) <= stepX / 2 && Math.abs(y - y(i)) <= stepY / 2) return i;
    }
    return -1;
  }
}
