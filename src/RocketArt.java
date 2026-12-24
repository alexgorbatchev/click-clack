package com.alexgorbatchev.clickclack;

import static com.alexgorbatchev.clickclack.R.drawable.*;
import static java.lang.Math.*;

import android.graphics.*;

final class RocketArt {
  static final int[] RAISED = {rk_horn, rk_grab, rk_burst, rk_balls};
  static final int[] FLAT = {rk_ufo0, rk_ufo1, rk_world0, rk_world1, rk_claw, rk_reach};
  private static final int[] SAUCERS = {rk_ufo0, rk_ufo1};
  private static final int[] LIGHTS = {0xffff5038, 0xff48a8ff, 0xff70f060, 0xffffc840};
  private static final int STARS = 26;
  private final Pieces pieces;
  private final Rocket toy;
  private final Paint p = new Paint(Paint.ANTI_ALIAS_FLAG);
  private final Paint veil = new Paint();
  private final Path scene = new Path(), window = new Path();
  private final Shader warm = Painter.halo(0xffffa02c), violet = Painter.halo(0xff6a3cc8);
  private final Shader[] lights = new Shader[4];

  RocketArt(Pieces pieces, Rocket toy) {
    this.pieces = pieces;
    this.toy = toy;
    scene.addRoundRect(2, 1, 398, 470, 31, 31, Path.Direction.CW);
    veil.setShader(new LinearGradient(0, 0, 0, 1, 0, 0xff000000, Shader.TileMode.CLAMP));
    veil.setXfermode(new PorterDuffXfermode(PorterDuff.Mode.DST_IN));
    for (int i = 0; i < 4; i++) lights[i] = Painter.halo(LIGHTS[i]);
    window.addCircle(0, 0, 33, Path.Direction.CW);
  }

  void draw(Canvas c) {
    c.save();
    c.clipPath(scene);
    float away = 1100 * max(0, toy.height - Rocket.CRUISE);
    float space = toy.space.depth();
    space(c, space);
    if (away < 440) {
      night(c, away);
      pieces.draw(rk_pad, 60, 378 + away, 280, 64);
    }
    if (toy.dust > 0) dust(away);
    fireworks();
    saucers(c);
    arm(c);
    ship(c);
    balls();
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
    for (int i = 0; i < 3; i++) {
      float y = toy.space.worldY(i), r = Space.WORLD_R[i], swell = toy.space.worlds[i].value;
      c.save();
      c.translate(Space.WORLD_X[i], y);
      c.scale(1 + .16f * swell, 1 - .16f * swell);
      c.rotate(16 * swell);
      if (abs(swell) > .02f) pieces.glow(warm, 0, 0, 2 * r, .5f * min(1, abs(swell)) * depth);
      if (i == 1) pieces.draw(rk_planet, -79, -50, 158, 101, alpha);
      else pieces.draw(i == 0 ? rk_world0 : rk_world1, -r, -r, 2 * r, 2 * r, alpha);
      c.restore();
    }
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

  private void fireworks() {
    for (Space.Burst b : toy.space.bursts) {
      if (b.at <= 0) continue;
      float t = b.at / 1.3f, out = 1 - (1 - t) * (1 - t), fade = 1 - t * t;
      pieces.glow(lights[b.color], b.x, b.y, 30 + 60 * out, .8f * (1 - t));
      for (int i = 0; i < 18; i++) {
        float ring = i % 3 == 0 ? .55f : 1, a = (float) PI * i / 9, reach = 78 * out * ring;
        float x = b.x + reach * (float) cos(a), y = b.y + reach * (float) sin(a) + 34 * t * t;
        pieces.glow(lights[(b.color + i % 2) % 4], x, y, 13 - 6 * t, fade);
        if (i % 2 == 1) continue;
        float size = 11 - 5 * t;
        pieces.draw(star, x - size / 2, y - size / 2, size, size, round(255 * fade));
      }
    }
  }

  private void saucers(Canvas c) {
    for (int i = 0; i < 2; i++) {
      Space.Saucer s = toy.space.saucers[i];
      float bounce = abs((float) sin((1 - s.hop) * PI * 2.5)) * s.hop * 14;
      pieces.glow(lights[2 + i], s.x, s.y + 20, 48, .25f + .5f * s.hop);
      c.save();
      c.translate(s.x, s.y - bounce);
      c.rotate(360 * s.spin * s.spin * (3 - 2 * s.spin));
      pieces.draw(SAUCERS[i], -45, -44, 90, 72);
      c.restore();
    }
  }

  private void arm(Canvas c) {
    if (toy.space.grab < 0) return;
    float length = toy.space.length;
    c.save();
    c.translate(toy.x(), toy.y() + 20);
    c.rotate((float) toDegrees(toy.space.armAngle()));
    pieces.draw(rk_reach, 0, -8, max(1, length), 16);
    pieces.draw(rk_claw, length - 11, -21, 56, 42);
    c.restore();
  }

  private void balls() {
    for (Space.Glow b : toy.space.balls) {
      float r = 13 * Mechanisms.clamp(b.left * 2);
      pieces.glow(lights[b.color], b.x, b.y, 2.6f * r, .75f);
      pieces.draw(Painter.BALLS[b.color], b.x - r, b.y - r, 2 * r, 2 * r);
    }
    for (Space.Twinkle t : toy.space.twinkles) {
      float size = 30 * (float) sin(PI * t.left);
      pieces.glow(warm, t.x, t.y, size, .6f * t.left);
      pieces.draw(star, t.x - size / 2, t.y - size / 2, size, size);
    }
  }

  private void ship(Canvas c) {
    float shiver = toy.burn * (toy.height < Rocket.CRUISE ? 1.6f : .6f);
    float x = toy.x() + shiver * (float) sin(toy.flicker * 71);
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
    if (toy.toot > 0) {
      p.setStyle(Paint.Style.STROKE);
      p.setStrokeWidth(5);
      for (int i = 0; i < 3; i++) {
        float t = 1 - toy.toot - .13f * i;
        if (t <= 0) continue;
        p.setColor(0xffffe49a);
        p.setAlpha(round(230 * toy.toot));
        c.drawArc(-120 * t, -100 - 120 * t, 120 * t, -100 + 120 * t, 215, 110, false, p);
      }
      p.setStyle(Paint.Style.FILL);
    }
    c.restore();
  }

  private void controls(Canvas c) {
    float y = 612 - 142 * toy.lever.value;
    pieces.raised(boltknob, 76 - 40, y - 40, 80, 80, 12);
    rocker(toy.lamp ? rk_lampon : rk_lampoff, 158, toy.lamp);
    boolean down = toy.legs.target == 1;
    rocker(down ? rk_legon : rk_legoff, 218, down);
    push(c, Rocket.HORN, rk_horn, 278, 482, 50, 61);
    push(c, Rocket.ARM, rk_grab, 338, 482, 50, 61);
    push(c, Rocket.BURST, rk_burst, 159, 586, 54, 54);
    push(c, Rocket.BALLS, rk_balls, 223, 586, 54, 54);
    float press = toy.button.value, size = 1 - .05f * press;
    c.save();
    c.translate(324, 584 + 4 * press);
    c.scale(.72f * size, .72f * size);
    pieces.raised(rk_launch, -65, -65, 130, 134, 7 - 4 * press);
    c.restore();
    // The cage swings up on its top edge and comes to rest leaning back.
    double angle = toRadians(100 * toy.cover.value);
    float height = (float) cos(angle), near = 1 + .07f * (float) sin(angle);
    c.save();
    c.translate(324, 531);
    c.scale(.72f * near, .72f * (abs(height) < .04f ? .04f : height));
    if (height > .2f) pieces.shadow(rk_cover, -78, -10, 156, 162, 6 + 30 * (float) sin(angle));
    pieces.light(height < 0 ? .72f : 1 - .2f * (float) sin(angle));
    pieces.draw(rk_cover, -78, -10, 156, 162);
    pieces.light(1);
    c.restore();
  }

  private void rocker(int id, float x, boolean lit) {
    if (lit) pieces.glow(warm, x, 482, 50, .3f);
    pieces.raised(id, x - 26, 482 - 31, 52, 62, lit ? 2 : 5);
  }

  private void push(Canvas c, int button, int id, float x, float y, float w, float h) {
    float down = toy.plays[button].value, size = 1 - .06f * down;
    c.save();
    c.translate(x, y + 3 * down);
    c.scale(size, size);
    pieces.raised(id, -w / 2, -h / 2, w, h, 6 - 4 * down);
    c.restore();
  }
}
