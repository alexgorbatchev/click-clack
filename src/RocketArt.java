package com.alexgorbatchev.clickclack;

import static com.alexgorbatchev.clickclack.R.drawable.*;
import static java.lang.Math.*;

import android.graphics.*;

final class RocketArt {
  private static final int STARS = 26;
  private final Pieces pieces;
  private final Rocket toy;
  private final Paint p = new Paint(Paint.ANTI_ALIAS_FLAG);
  private final Paint veil = new Paint();
  private final Path scene = new Path(), window = new Path();
  private final Shader warm = Painter.halo(0xffffa02c), violet = Painter.halo(0xff6a3cc8);

  RocketArt(Pieces pieces, Rocket toy) {
    this.pieces = pieces;
    this.toy = toy;
    scene.addRoundRect(2, 1, 398, 470, 31, 31, Path.Direction.CW);
    veil.setShader(new LinearGradient(0, 0, 0, 1, 0, 0xff000000, Shader.TileMode.CLAMP));
    veil.setXfermode(new PorterDuffXfermode(PorterDuff.Mode.DST_IN));
    window.addCircle(0, 0, 33, Path.Direction.CW);
  }

  void draw(Canvas c) {
    c.save();
    c.clipPath(scene);
    float away = 1100 * max(0, toy.height - Rocket.CRUISE);
    float space = Mechanisms.clamp(toy.height * 3 - .6f);
    space(c, space);
    if (away < 440) {
      night(c, away);
      pieces.draw(rk_pad, 60, 378 + away, 280, 64);
    }
    if (toy.dust > 0) dust(away);
    ship(c);
    c.restore();
    pieces.draw(rk_frame, 0, 0, 400, 676);
    pieces.raised(rk_panel, 0, 412, 400, 264, 5);
    controls(c);
  }

  // Soften the top of the night as it falls away, so space shows through without an edge.
  private void night(Canvas c, float away) {
    if (away == 0) {
      pieces.draw(night, 0, 0, 400, 426);
      return;
    }
    c.saveLayer(0, away, 400, away + 426, null);
    pieces.draw(night, 0, away, 400, 426);
    c.translate(0, away);
    c.scale(1, min(110, away));
    c.drawRect(0, 0, 400, 1, veil);
    c.restore();
  }

  private void space(Canvas c, float depth) {
    p.setColor(SKY);
    c.drawRect(0, 0, 400, 470, p);
    if (depth == 0) return;
    pieces.glow(violet, 90, 130, 330, .34f * depth);
    pieces.glow(violet, 360, 340, 240, .2f * depth);
    for (int i = 0; i < STARS; i++) {
      // Nearer stars are larger and pass sooner.
      float near = .35f + (i * 7 % 10) * .065f, size = 5 + 13 * near * (i % 3 == 0 ? 1 : .5f);
      float x = 14 + i * 230 % 372, y = (i * 191 + toy.drift * near) % 450 - 20;
      if (y < -20) y += 450;
      pieces.draw(star, x - size / 2, y - size / 2, size, size, round(255 * depth));
    }
    float far = toy.drift * .16f;
    int alpha = round(255 * depth);
    pieces.draw(rk_planet, 232, (far + 290) % 900 - 110, 158, 101, alpha);
    pieces.glow(warm, 68, (far + 700) % 900 - 64, 90, .3f * depth);
    pieces.draw(moon, 22, (far + 700) % 900 - 110, 92, 92, alpha);
  }

  private static final int SKY = 0xff002031;

  private void dust(float away) {
    float t = 1 - toy.dust;
    for (int i = -3; i <= 3; i++) {
      if (i == 0) continue;
      float size = 30 + 46 * t, x = 200 + i * (24 + 34 * t), y = 388 - 16 * t + away;
      pieces.draw(
          puff, x - size / 2, y - size / 2, size, size * .87f, round(235 * toy.dust * toy.dust));
    }
  }

  private void ship(Canvas c) {
    float shiver = toy.burn * (toy.height < Rocket.CRUISE ? 1.6f : .6f);
    float x = Rocket.X + toy.steer.value + shiver * (float) sin(toy.flicker * 71);
    c.save();
    c.translate(x, toy.y());
    c.rotate(toy.roll());
    if (toy.burn > 0) {
      float wave = 1 + .09f * (float) sin(toy.flicker * 47) + .06f * (float) sin(toy.flicker * 83);
      float w = 60 * (.6f + .45f * toy.burn), h = 124 * toy.burn * wave;
      pieces.glow(warm, 0, 112 + h * .35f, 40 + 70 * toy.burn, .7f * toy.burn);
      pieces.draw(rk_flame, -w / 2, 101, w, h);
    }
    for (int side = -1; side <= 1; side += 2) {
      c.save();
      c.scale(side, 1);
      c.translate(26 - 12 * (1 - toy.legs.value), 72 - 18 * (1 - toy.legs.value));
      c.rotate(58 * (1 - toy.legs.value));
      pieces.draw(rk_leg, -12, -12, 62, 66);
      c.restore();
    }
    p.setColor(toy.lamp ? 0xffc9822e : 0xff2c1a24);
    c.drawCircle(0, 0, 34, p);
    float bounce = abs((float) sin((1 - toy.hop) * PI * 2.5)) * toy.hop * 9;
    c.save();
    c.clipPath(window);
    pieces.friend(toy.friend, 0, 35 - bounce, 72);
    c.restore();
    pieces.draw(rk_ship, -66, -104, 132, 224);
    if (toy.lamp) {
      pieces.glow(warm, 0, 0, 62, .3f);
      pieces.glow(warm, 0, -94, 30, .9f);
      pieces.glow(warm, -52, 90, 26, .7f);
      pieces.glow(warm, 52, 90, 26, .7f);
    }
    c.restore();
  }

  private void controls(Canvas c) {
    float y = 612 - 142 * toy.lever.value;
    pieces.raised(boltknob, 76 - 40, y - 40, 80, 80, 12);
    rocker(toy.lamp ? rk_lampon : rk_lampoff, 484, toy.lamp);
    boolean down = toy.legs.target == 1;
    rocker(down ? rk_legon : rk_legoff, 600, down);
    float press = toy.button.value, size = 1 - .05f * press;
    c.save();
    c.translate(301, 546 + 5 * press);
    c.scale(size, size);
    pieces.raised(rk_launch, -65, -65, 130, 134, 7 - 4 * press);
    c.restore();
    // The cage swings up on its top edge and comes to rest leaning back.
    double angle = toRadians(112 * toy.cover.value);
    float height = (float) cos(angle), near = 1 + .07f * (float) sin(angle);
    c.save();
    c.translate(301, 474);
    c.scale(near, abs(height) < .04f ? .04f : height);
    if (height > .2f) pieces.shadow(rk_cover, -78, -10, 156, 162, 6 + 30 * (float) sin(angle));
    pieces.light(height < 0 ? .72f : 1 - .2f * (float) sin(angle));
    pieces.draw(rk_cover, -78, -10, 156, 162);
    pieces.light(1);
    c.restore();
  }

  private void rocker(int id, float y, boolean lit) {
    if (lit) pieces.glow(warm, 170, y, 60, .3f);
    pieces.raised(id, 135, y - 41, 70, 82, lit ? 2 : 5);
  }
}
