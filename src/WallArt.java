package com.alexgorbatchev.clickclack;

import static com.alexgorbatchev.clickclack.R.drawable.*;
import static java.lang.Math.*;

import android.graphics.*;

final class WallArt {
  static final int[] RAISED = {
    wl_plank, wl_bump_red, wl_bump_sun, wl_bump_sky, wl_toaster, wl_toast, wl_box, wl_lid, wl_cage,
    wl_tile0, wl_tile1, wl_tile2, wl_tile3, wl_flap, wl_trap, wl_cannon, wl_star, wl_ring
  };
  static final int[] FLAT = {wl_back, wl_coil, wl_fan, wl_lever};
  private static final int[] BUMPERS = {wl_bump_red, wl_bump_sun, wl_bump_sky};
  private static final int[] TILES = {wl_tile0, wl_tile1, wl_tile2, wl_tile3};
  private final Pieces pieces;
  private final Wall toy;
  private final Path window = new Path();
  private final Shader warm = Painter.halo(0xffffc85a);

  WallArt(Pieces pieces, Wall toy) {
    this.pieces = pieces;
    this.toy = toy;
    window.addCircle(Wall.FACE_X, Wall.FACE_Y, 36, Path.Direction.CW);
  }

  void draw(Canvas c) {
    pieces.draw(wl_back, 0, 0, 400, 676);
    face(c);
    dominoes(c);
    fan(c);
    bell(c);
    toaster();
    jack(c);
    trap(c);
    c.save();
    c.rotate(-62 * toy.flap * toy.flap, 76, 24);
    pieces.raised(wl_flap, 68, 16, 16, 136, 3);
    c.restore();
    bumpers(c);
    c.save();
    c.translate(Wall.SEE_X, Wall.SEE_Y);
    c.rotate(toy.angle());
    pieces.raised(wl_plank, -92, -12, 184, 24, 6);
    c.restore();
    pieces.raised(pivot, Wall.SEE_X - 17, Wall.SEE_Y - 17, 34, 34, 3);
    for (Wall.Ball b : toy.balls) {
      float r = Wall.RADIUS * 19 / 18;
      pieces.raised(Painter.BALLS[b.color], b.x - r, b.y - r, 2 * r, 2 * r, 4);
      c.save();
      c.rotate(b.rotation, b.x, b.y);
      pieces.draw(star, b.x + 1, b.y - 5, 8, 8, 222);
      c.restore();
    }
    float down = Mechanisms.clamp(abs(toy.recoil.value));
    pieces.raised(wl_cannon, Wall.CANNON_X - 29, 545 + 12 * down, 58, 108, 7);
    float press = toy.star.value, size = .88f - .05f * press;
    if (toy.wave >= 0) pieces.glow(warm, Wall.STAR_X, Wall.STAR_Y, 90, .6f);
    c.save();
    c.translate(Wall.STAR_X, Wall.STAR_Y + 4 * press);
    c.scale(size, size);
    pieces.raised(wl_star, -41, -41, 82, 86, 7 - 4 * press);
    c.restore();
    for (Wall.Spark s : toy.sparks) {
      float t = 1 - s.left, wide = 26 + 34 * t;
      pieces.draw(
          puff, s.x - wide / 2, s.y - wide * .45f - 12 * t, wide, wide * .87f, round(220 * s.left));
    }
  }

  private void face(Canvas c) {
    float bounce = abs((float) sin((1 - toy.hop) * PI * 2.5)) * toy.hop * 12;
    c.save();
    c.clipPath(window);
    pieces.friend(toy.guest, Wall.FACE_X, Wall.FACE_Y + 38 - bounce, 78);
    c.restore();
    pieces.raised(wl_ring, Wall.FACE_X - 44, Wall.FACE_Y - 44, 88, 88, 4);
  }

  private void dominoes(Canvas c) {
    c.save();
    c.translate(Wall.SHELF_X, Wall.SHELF_Y - 5);
    c.rotate(Wall.SHELF_TILT);
    // The far end falls last and lies underneath.
    for (int i = Wall.DOMINOES - 1; i >= 0; i--) {
      float t = toy.fallen[i], lean = i == Wall.DOMINOES - 1 ? 84 : 66;
      c.save();
      c.rotate(lean * t * t, 32 + 26 * i, 0);
      pieces.raised(TILES[i % 4], 18 + 26 * i, -53, 16, 56, 3);
      c.restore();
    }
    c.restore();
  }

  private void fan(Canvas c) {
    c.save();
    c.rotate(toy.spin, Wall.FAN_X, Wall.FAN_Y);
    pieces.draw(wl_fan, Wall.FAN_X - 33, Wall.FAN_Y - 33, 66, 66);
    c.restore();
    pieces.raised(wl_cage, Wall.FAN_X - 37, Wall.FAN_Y - 37, 74, 74, 5);
    float gust = Mechanisms.clamp(toy.fan);
    if (gust == 0) return;
    for (int i = 0; i < 6; i++) {
      float t = ((toy.fan * 1.7f + i * .37f) % 1 + 1) % 1, x = 100 + 205 * t;
      float y = 404 + 13 * i + 4 * (float) sin(t * 9 + i);
      pieces.draw(puff, x, y - 5, 34, 11, round(150 * gust * (float) sin(PI * t)));
    }
  }

  private void bell(Canvas c) {
    float ring = Mechanisms.clamp(abs(toy.bell.speed) / 640);
    if (ring > .03f) pieces.glow(warm, Wall.BELL_X, Wall.BELL_Y, 52, .6f * ring);
    c.save();
    c.rotate(toy.bell.value, Wall.BELL_X, 422);
    pieces.raised(sb_gong, Wall.BELL_X - 24, 415, 48, 56, 5);
    c.restore();
  }

  private void toaster() {
    float up = toy.toast.value;
    pieces.raised(wl_toast, 84, 284 - 42 * up, 40, 44, 2);
    pieces.raised(wl_toast, 128, 284 - 36 * up, 40, 44, 2);
    pieces.raised(wl_toaster, 74, 286, 104, 78, 6);
    pieces.draw(wl_lever, 138, 334 - 18 * Mechanisms.clamp(up), 24, 14);
  }

  private void jack(Canvas c) {
    float up = max(0, toy.jack.value), open = Mechanisms.clamp(up * 1.6f);
    // The lid turns on the right corner, behind whoever jumps out.
    c.save();
    c.translate(381, 304);
    c.rotate(84 * open);
    pieces.raised(wl_lid, -96, -12, 106, 24, 4);
    c.restore();
    if (up > .02f) {
      float top = 308 - 48 * up;
      c.save();
      c.clipRect(270, 120, 392, 312);
      pieces.draw(wl_coil, 312, top, 40, max(1, 330 - top));
      pieces.friend(toy.friend, 332, top + 12, 72);
      c.restore();
    }
    pieces.raised(wl_box, 292, 302, 96, 78, 6);
  }

  private void trap(Canvas c) {
    float turn = 82 * toy.trap.value;
    for (int side = -1; side <= 1; side += 2) {
      c.save();
      c.translate(side < 0 ? Wall.TRAP_LEFT - 1 : Wall.TRAP_RIGHT + 1, Wall.TRAP_Y);
      c.scale(-side, 1);
      c.rotate(turn);
      pieces.raised(wl_trap, -4, -8, 56, 16, 4);
      c.restore();
    }
  }

  private void bumpers(Canvas c) {
    for (int i = 0; i < 3; i++) {
      float lit = toy.bump[i], r = 29 + 5 * lit * (float) sin(lit * PI);
      if (lit > 0) pieces.glow(warm, Wall.BUMP_X[i], Wall.BUMP_Y[i], 66, .8f * lit);
      pieces.raised(BUMPERS[i], Wall.BUMP_X[i] - r, Wall.BUMP_Y[i] - r, 2 * r, 2 * r, 6);
      if (lit > 0) pieces.glow(warm, Wall.BUMP_X[i], Wall.BUMP_Y[i], 34, .6f * lit);
    }
  }

  void icon() {
    pieces.raised(wl_star, -29, -34, 58, 61, 3);
    pieces.raised(greenball, 14, -37, 19, 19, 2);
    pieces.raised(blueball, -33, 8, 19, 19, 2);
  }
}
