package com.alexgorbatchev.clickclack;

import static com.alexgorbatchev.clickclack.R.drawable.*;
import static java.lang.Math.*;

import android.graphics.*;

final class LiftArt {
  private static final int[] DARK = {lift_redoff, lift_sunoff, lift_skyoff, lift_leafoff};
  private static final int[] LIT = {lift_redon, lift_sunon, lift_skyon, lift_leafon};
  private static final float SIZE = 104, FLOOR = 53;
  private final Pieces pieces;
  private final Lift toy;
  private final Shader warm = Painter.halo(0xffffb648);

  LiftArt(Pieces pieces, Lift toy) {
    this.pieces = pieces;
    this.toy = toy;
  }

  void draw(Canvas c) {
    pieces.draw(lift_back, 0, 0, 400, 676);
    float x = Lift.SHAFT_X, y = Lift.floorY(toy.at);
    pieces.draw(lift_cable, x - 4, 70, 8, max(1, y - 136));
    pieces.draw(lift_cabin, x - 52, y - 56, 104, 116);
    pieces.glow(warm, x, y - 30, 62, .3f);

    // Everyone walks behind the wall between the shaft and the rooms.
    float t = toy.walk * toy.walk * (3 - 2 * toy.walk), across = (Lift.ROOM_X - x) * t;
    int here = round(toy.at);
    for (int floor = 0; floor < Lift.FLOORS; floor++) {
      boolean boarding = toy.walk > 0 && floor == here;
      friend(toy.rooms[floor], Lift.ROOM_X - (boarding ? across : 0), Lift.floorY(floor));
    }
    friend(toy.rider, x + across, y);

    float open = 46 * toy.door.value;
    c.save();
    c.clipRect(x - 49, y - 50, x + 49, y + 54);
    pieces.raised(lift_door, x - 49 - open, y - 50, 50, 104, 3);
    pieces.raised(lift_door, x - 1 + open, y - 50, 50, 104, 3);
    c.restore();
    pieces.raised(lift_frame, x - 62, y - 76, 124, 142, 6);
    pieces.shadow(lift_front, 0, 0, 400, 676, 7);
    pieces.draw(lift_front, 0, 0, 400, 676);

    c.save();
    c.rotate(60 - 40 * toy.at, x, 60);
    pieces.raised(lift_needle, x - 9, 28, 18, 42, 2);
    c.restore();
    c.save();
    c.rotate(toy.bell.value, Lift.BUTTON_X, 20);
    pieces.raised(sb_gong, Lift.BUTTON_X - 29, 11, 58, 68, 6);
    c.restore();
    for (int i = 0; i < Lift.FLOORS; i++) {
      float cy = Lift.floorY(i), down = toy.caps[i].value, r = 39 - 1.8f * down;
      boolean lit = toy.calls.contains(i);
      if (lit) pieces.glow(warm, Lift.BUTTON_X, cy, 66, .55f);
      pieces.raised(
          lit ? LIT[i] : DARK[i], Lift.BUTTON_X - r, cy - r + 3 * down, 2 * r, 2 * r, 7 - 4 * down);
      if (lit) pieces.glow(warm, Lift.BUTTON_X, cy, 34, .5f);
    }
  }

  private void friend(int index, float x, float y) {
    if (index == Lift.EMPTY) return;
    float left = toy.hop[index], bounce = abs((float) sin((1 - left) * PI * 2.5)) * left * 11;
    if (toy.walk > 0) bounce += abs((float) sin(toy.walk * PI * 3)) * 4;
    pieces.friend(index, x, y + FLOOR - bounce, SIZE);
  }
}
