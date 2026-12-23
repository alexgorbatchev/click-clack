package com.alexgorbatchev.clickclack;

// Eight places for the toy buttons and the gear, measured from the corner of a toy: two rows
// below it on an upright screen, or two columns beside it on a wide one.
final class Shelf {
  static final int SLOTS = 8;
  float size, stepX, stepY;
  private float firstX, firstY;
  private int columns;

  void below(float middle, float step) {
    set(4, 200, middle, 100, step, .8f);
  }

  void beside(float middle, float step) {
    set(2, middle, 338, step, 164, Math.min(1.1f, step / 112));
  }

  private void set(int columns, float x, float y, float stepX, float stepY, float size) {
    this.columns = columns;
    this.stepX = stepX;
    this.stepY = stepY;
    this.size = size;
    firstX = x - stepX * (columns - 1) / 2;
    firstY = y - stepY * (SLOTS / columns - 1) / 2;
  }

  float x(int slot) {
    return firstX + slot % columns * stepX;
  }

  float y(int slot) {
    return firstY + slot / columns * stepY;
  }

  int at(float x, float y) {
    for (int i = 0; i < SLOTS; i++) {
      if (Math.abs(x - x(i)) <= stepX / 2 && Math.abs(y - y(i)) <= stepY / 2) return i;
    }
    return -1;
  }
}
