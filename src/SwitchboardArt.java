package com.alexgorbatchev.clickclack;

import static com.alexgorbatchev.clickclack.R.drawable.*;
import static java.lang.Math.*;

import android.graphics.*;

// Parts that spin are strips of one pose lit from successive angles. Turning the picture
// one way and choosing the light that turned the other keeps every highlight in place.
final class SwitchboardArt {
  static final int[] LAYERS = {
    sb_back,
    sb_wheel,
    friends,
    sb_gear,
    sb_arm,
    sb_pinion,
    sb_wheelshade,
    sb_fox,
    sb_bunny,
    sb_bear,
    sb_raccoon,
    sb_armshade,
    sb_beadoff,
    sb_beadon,
    sb_gong,
    sb_grip,
    sb_shaft,
    sb_tipred,
    sb_tipsun,
    sb_tipsky,
    sb_redoff,
    sb_sunoff,
    sb_skyoff,
    sb_redon,
    sb_sunon,
    sb_skyon
  };
  private static final int[] CABINS = {sb_fox, sb_bunny, sb_bear, sb_raccoon};
  private static final int[] DARK = {sb_redoff, sb_sunoff, sb_skyoff};
  private static final int[] LIT = {sb_redon, sb_sunon, sb_skyon};
  private static final int[] TIPS = {sb_tipred, sb_tipsun, sb_tipsky};
  // Marquee sockets on the left, from the counter up to the bell. The right side mirrors them.
  private static final float[] LAMP_X = {12, 12, 12, 12, 12, 12, 12, 12, 30, 72, 117, 160};
  private static final float[] LAMP_Y = {376, 331, 286, 241, 196, 151, 106, 61, 28, 12, 12, 12};
  private static final float ARM = 54, REST = -140;

  private final Pieces pieces;
  private final Switchboard toy;
  private final Paint p = new Paint(Paint.ANTI_ALIAS_FLAG | Paint.FILTER_BITMAP_FLAG);
  private final Paint light = new Paint(Paint.ANTI_ALIAS_FLAG);
  private final Rect src = new Rect();
  private final RectF dst = new RectF();
  private final Shader[] halos = {
    Painter.halo(0xffff2410), Painter.halo(0xffffa51e), Painter.halo(0xff2f90ff)
  };
  private final Shader warm = Painter.halo(0xffffb648);
  private Canvas c;

  SwitchboardArt(Pieces pieces, Switchboard toy) {
    this.pieces = pieces;
    this.toy = toy;
    light.setXfermode(new PorterDuffXfermode(PorterDuff.Mode.ADD));
  }

  void icon(Canvas canvas, float cx, float cy) {
    pieces.canvas = canvas;
    pieces.raised(sb_icon, cx - 29, cy - 29, 58, 58, 3);
  }

  void draw(Canvas canvas) {
    c = pieces.canvas = canvas;
    pieces.draw(sb_back, 0, 0, 400, 676);
    c.save();
    c.clipRect(20, 0, 380, 403);
    glow(warm, Switchboard.HUB_X, Switchboard.HUB_Y, 235, .34f * toy.power);
    wheel();
    for (int i = 0; i < Switchboard.CARS; i++) cabin(i);
    c.restore();
    marquee();
    gong();
    crank();
    for (int i = 0; i < 3; i++) lever(i);
  }

  private void glow(Shader shader, float x, float y, float radius, float opacity) {
    if (opacity <= .004f) return;
    c.save();
    c.translate(x, y);
    c.scale(radius, radius);
    light.setShader(shader);
    light.setAlpha(round(255 * min(1, opacity)));
    c.drawCircle(0, 0, 1, light);
    c.restore();
  }

  // Strips hold count poses over sector degrees, the angle at which the part looks the same again.
  private void spin(
      int id, int count, float sector, float angle, float x, float y, float w, float h) {
    Bitmap strip = pieces.image(id);
    int width = strip.getWidth(), height = strip.getHeight();
    float at = angle % sector;
    if (at < 0) at += sector;
    at *= count / sector;
    int first = (int) at % count;
    dst.set(x, y, x + w, y + h);
    p.setAlpha(255);
    src.set(0, first * height / count, width, (first + 1) * height / count);
    c.drawBitmap(strip, src, dst, p);
    int next = (first + 1) % count;
    p.setAlpha(round(255 * (at - (int) at)));
    src.set(0, next * height / count, width, (next + 1) * height / count);
    c.drawBitmap(strip, src, dst, p);
  }

  private void bulb(int color, float x, float y, float radius, float level) {
    pieces.draw(DARK[color], x - radius, y - radius, 2 * radius, 2 * radius);
    if (level > 0)
      pieces.draw(
          LIT[color],
          x - radius,
          y - radius,
          2 * radius,
          2 * radius,
          round(255 * Mechanisms.clamp(level)));
  }

  private void wheel() {
    float hx = Switchboard.HUB_X, hy = Switchboard.HUB_Y, r = Switchboard.RADIUS;
    float angle = toy.wheel();
    c.save();
    c.translate(8, 19);
    c.rotate(angle, hx, hy);
    pieces.draw(sb_wheelshade, hx - 144, hy - 144, 288, 288);
    c.restore();
    for (int i = 0; i < Switchboard.BULBS; i++) shine(i, 62, .3f);
    c.save();
    c.rotate(angle, hx, hy);
    spin(sb_wheel, 4, 90, angle, hx - 134, hy - 134, 268, 268);
    c.restore();
    for (int i = 0; i < Switchboard.BULBS; i++) {
      double a = toRadians(Switchboard.bulbAngle(i) + angle);
      float x = hx + r * (float) sin(a), y = hy - r * (float) cos(a);
      bulb(Switchboard.color(i), x, y, 14 + 3.5f * toy.flash[i], toy.glow[i]);
    }
    for (int i = 0; i < Switchboard.BULBS; i++) shine(i, 34, .42f);
  }

  private void shine(int i, float radius, float strength) {
    double a = toRadians(Switchboard.bulbAngle(i) + toy.wheel());
    float x = Switchboard.HUB_X + Switchboard.RADIUS * (float) sin(a);
    float y = Switchboard.HUB_Y - Switchboard.RADIUS * (float) cos(a);
    float level = toy.glow[i] * (.7f + .3f * toy.power) + toy.flash[i] * .9f;
    glow(halos[Switchboard.color(i)], x, y, radius * (1 + .55f * toy.flash[i]), strength * level);
  }

  private void cabin(int i) {
    float x = toy.carX(i), y = toy.carY(i), t = 1 - toy.hop[i];
    float jump = toy.hop[i] == 0 ? 0 : abs((float) sin(t * PI * 2.5)) * toy.hop[i] * 13;
    c.save();
    c.rotate((float) -toDegrees(toy.tilt[i]), x, y);
    // Passengers are the animals from the door, seated behind the tub.
    Bitmap photo = pieces.image(friends);
    int half = photo.getWidth() / 2, left = i % 2 * half, top = i / 2 * half;
    src.set(left, top, left + half, top + half);
    c.save();
    c.clipRect(x - 36, y + 12, x + 36, y + 68);
    dst.set(x - 37, y + 13, x + 37, y + 87);
    dst.offset(0, -jump);
    p.setAlpha(255);
    c.drawBitmap(photo, src, dst, p);
    c.restore();
    pieces.raised(CABINS[i], x - 48, y - 13, 96, 106, 9);
    c.restore();
  }

  private void marquee() {
    float reach = toy.power * (LAMP_X.length + .8f);
    for (int i = 0; i < LAMP_X.length; i++) {
      float level = Mechanisms.clamp(reach - i);
      // Lamps near the top of the climb shimmer as the wheel runs.
      level *= .86f + .14f * (float) sin(toy.turn * .07f + i * 1.7f);
      level = Mechanisms.clamp(level + toy.burst * .5f);
      for (int side = 0; side < 2; side++) {
        float x = side == 0 ? LAMP_X[i] : 400 - LAMP_X[i], y = LAMP_Y[i];
        pieces.draw(sb_beadoff, x - 9.5f, y - 9.5f, 19, 19);
        if (level <= 0) continue;
        pieces.draw(sb_beadon, x - 9.5f, y - 9.5f, 19, 19, round(255 * level));
        glow(warm, x, y, 25 + 9 * toy.burst, .5f * level);
      }
    }
  }

  private void gong() {
    float t = 1 - toy.burst;
    glow(warm, 200, 52, 70, .8f * toy.burst);
    c.save();
    c.rotate(toy.gong.value, 200, 16);
    pieces.raised(sb_gong, 171, 7, 58, 68, 6);
    c.restore();
    if (toy.burst == 0) return;
    for (int i = 0; i < 9; i++) {
      double a = toRadians(-20 + i * 27.5);
      float out = 34 + 96 * (1 - (1 - t) * (1 - t));
      float x = 200 + out * 1.25f * (float) cos(a), y = 46 + out * .8f * (float) sin(a);
      float size = (i % 2 == 0 ? 26 : 18) * (1 - .5f * t);
      c.save();
      c.rotate(t * (i % 2 == 0 ? 170 : -130), x, y);
      pieces.draw(
          star, x - size / 2, y - size / 2, size, size, round(255 * min(1, 2.2f * toy.burst)));
      c.restore();
    }
  }

  private void crank() {
    float x = Switchboard.CRANK_X, y = Switchboard.CRANK_Y;
    float gear = toy.turn, pinion = 10.5f - 3 * toy.turn;
    c.save();
    c.rotate(pinion, 171.8f, 457.7f);
    spin(sb_pinion, 3, 45, pinion, 140.8f, 426.7f, 62, 62);
    c.restore();
    c.save();
    c.rotate(gear, x, y);
    spin(sb_gear, 2, 60, gear, x - 83, y - 83, 166, 166);
    c.restore();
    float angle = gear + REST;
    c.save();
    c.translate(3, 8);
    c.rotate(angle, x, y);
    pieces.draw(sb_armshade, x - 34, y - 34, 122, 68);
    c.restore();
    c.save();
    c.rotate(angle, x, y);
    spin(sb_arm, 12, 360, angle, x - 24, y - 24, 102, 48);
    c.restore();
    double a = toRadians(angle);
    float gx = x + ARM * (float) cos(a), gy = y + ARM * (float) sin(a) - 3;
    float down = toy.grip.value, r = 33 - 2 * down;
    pieces.raised(sb_grip, gx - r, gy - r + 2 * down, 2 * r, 2 * r, 13 - 6 * down);
  }

  private void lever(int i) {
    float x = 276, y = Switchboard.ROWS[i], at = toy.levers[i].value;
    // Seen from the front, a lever standing upright is hidden behind its own tip.
    double lean = toRadians(35 * (2 * at - 1));
    float reach = 52 * (float) sin(lean), upright = (float) cos(lean);
    float lit = toy.glow[2 - i];
    glow(halos[i], 349, y, 48, .55f * lit);
    bulb(i, 349, y, 15, lit);
    glow(halos[i], 349, y, 27, .35f * lit);
    c.save();
    c.scale(reach < 0 ? -1 : 1, 1, x, y);
    pieces.raised(sb_shaft, x, y - 13, max(1, abs(reach)), 24, 3);
    c.restore();
    float r = 29 * (.9f + .1f * upright);
    pieces.raised(TIPS[i], x + reach - r, y - r - 3 * upright, 2 * r, 2 * r, 7 + 5 * upright);
  }
}
