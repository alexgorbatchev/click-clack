package com.alexgorbatchev.clickclack;

import static com.alexgorbatchev.clickclack.R.drawable.*;
import static java.lang.Math.*;

import android.graphics.*;

final class LatchesArt {
  private static final int[] LEAVES = {cub_hook, cub_dial, cub_buttons, cub_maze};
  private static final int[] DARK = {cub_redoff, cub_sunoff, cub_skyoff};
  private static final int[] LIT = {cub_redon, cub_sunon, cub_skyon};
  private static final int[] EDGES = {0xff8a1f12, 0xffa06a08, 0xff1f6326, 0xff0b4a80};
  private static final int[] CAP_EDGES = {0xff8a1f12, 0xffa06a08, 0xff0b4a80};
  private static final float FACE = 12, POST = 171, HOOK_X = 74, HOOK_Y = 196;
  final int[] hookViews, dialViews, pressViews, slideViews;
  private final Pieces pieces;
  private final Hinged hinged;
  private final Latches toy;
  private boolean solid;
  private final Shader warm = Painter.halo(0xffffb648);

  LatchesArt(Pieces pieces, Hinged hinged, Latches toy) {
    this.pieces = pieces;
    this.hinged = hinged;
    this.toy = toy;
    hookViews = pieces.views("latch_hook");
    dialViews = pieces.views("latch_dial");
    pressViews = pieces.views("latch_press");
    slideViews = pieces.views("latch_slide");
  }

  void draw(Canvas c) {
    pieces.draw(cub_frame, 0, 0, 400, 676);
    for (int i = 0; i < Latches.COUNT; i++) {
      c.save();
      c.translate(Latches.X[i], Latches.Y[i]);
      cubby(c, i);
      c.restore();
    }
    if (toy.party > 0) party(c);
  }

  private void cubby(Canvas c, int i) {
    float open = Mechanisms.clamp(toy.swing[i].value);
    float jiggle = (float) sin(toy.shake[i] * 70) * toy.shake[i] * 8;
    float down = Mechanisms.clamp(open * 1.5f);
    down = down * down * (3 - 2 * down);
    float left = toy.hop[i], hop = abs((float) sin((1 - left) * PI * 2.5)) * left * 9;
    c.save();
    c.clipRect(-3, -3, 153, 307);
    pieces.friend(toy.friend[i], 75 + 16 * down, 124 + 103 * down - hop, 106 + 12 * down);
    c.restore();

    hinged.set(open, 3, 30, 75, 152, 1700);
    if (i != Latches.HOOK) {
      // The bolt slides back into the door.
      float reach = 118 + 40 * toy.latch[i].value;
      hinged.part(cub_tongue, reach - 27, 196, 54, 24, -4, 8, 0xff5c6670);
    }
    hinged.shadow(LEAVES[i], -1, -1, 152, 306, -5, 4 + 14 * hinged.open());
    hinged.part(LEAVES[i], -1, -1, 152, 306, -5, FACE, EDGES[i]);
    hinged.strap(strap, 18, 18, 44, FACE);
    hinged.strap(strap, 242, 18, 44, FACE);
    pieces.raised(cub_hinge, -13, 10, 25, 60, 3);
    pieces.raised(cub_hinge, -13, 234, 25, 60, 3);
    if (i == Latches.HOOK) pieces.raised(cub_eye, POST - 15, HOOK_Y - 21, 30, 58, 3);
    else pieces.raised(cub_strike, POST - 15, 179, 30, 58, 4);
    // Undone latches keep one pose, so once the door has turned a few degrees their rendered
    // views take over.
    int turned = round(255 * Mechanisms.clamp(hinged.open() * 12));
    solid = turned < 255;
    if (i == Latches.HOOK) hook(jiggle);
    if (i == Latches.DIAL) dial(jiggle);
    if (i == Latches.BUTTONS) for (int b = 0; b < 3; b++) button(b);
    if (i == Latches.MAZE) {
      float at = toy.latch[i].value, x = Latches.slotX(at), y = Latches.slotY(at);
      hinged.shadow(cub_slider, x - 26, y - 26, 52, 52, FACE, 9);
      if (solid) hinged.ball(cub_slider, x, y, 52, 38);
    }
    if (turned == 0) return;
    if (i == Latches.HOOK) hinged.view(hookViews, -6, 94, 104, 216, FACE, 26, turned);
    if (i == Latches.DIAL) hinged.view(dialViews, 29, 121, 162, 254, FACE, 38, turned);
    if (i == Latches.BUTTONS) hinged.view(pressViews, 19, 131, 155, 259, FACE, 20, turned);
    if (i == Latches.MAZE) hinged.view(slideViews, 86, 138, 220, 272, FACE, 51, turned);
  }

  private void hook(float jiggle) {
    float angle = -135 * (1 - toy.latch[Latches.HOOK].value) + jiggle;
    hinged.rotate(angle, HOOK_X, HOOK_Y);
    hinged.shadow(cub_arm, HOOK_X - 19.8f, HOOK_Y - 19.8f, 131.4f, 52.2f, FACE, 6);
    if (solid)
      hinged.part(cub_arm, HOOK_X - 19.8f, HOOK_Y - 19.8f, 131.4f, 52.2f, FACE, 34, 0xff9c640a);
  }

  private void dial(float jiggle) {
    float x = Latches.DIAL_X, y = Latches.DIAL_Y;
    hinged.rotate(toy.dialAngle() + jiggle * 3, x, y);
    hinged.shadow(cub_knob, x - 46, y - 46, 92, 92, FACE, 8);
    if (solid) hinged.part(cub_knob, x - 46, y - 46, 92, 92, FACE, 46, 0xff8a1f12);
  }

  private void button(int b) {
    float x = Latches.BUTTON_X[b], y = Latches.BUTTON_Y[b], at = toy.caps[b].value;
    float r = 25.5f - 1.4f * at;
    hinged.shadow(DARK[b], x - r, y - r, 2 * r, 2 * r, FACE, 7 - 5 * at);
    if (solid)
      hinged.part(
          toy.down[b] ? LIT[b] : DARK[b],
          x - r,
          y - r,
          2 * r,
          2 * r,
          FACE,
          36 - 9 * at,
          CAP_EDGES[b]);
    if (toy.down[b])
      pieces.glow(warm, hinged.x(x, 30), hinged.y(x, y, 30), 40, .5f * (1 - hinged.open()));
  }

  private void party(Canvas c) {
    float t = 1 - toy.party, out = 1 - (1 - t) * (1 - t);
    for (int i = 0; i < 14; i++) {
      double a = toRadians(i * 360 / 14f + 40 * t);
      float x = 200 + 210 * out * (float) cos(a), y = 338 + 330 * out * (float) sin(a);
      float size = i % 2 == 0 ? 44 : 30;
      c.save();
      c.rotate(t * (i % 2 == 0 ? 200 : -160), x, y);
      int alpha = round(255 * min(1, 2.4f * toy.party));
      pieces.draw(star, x - size / 2, y - size / 2, size, size, alpha);
      c.restore();
    }
  }
}
