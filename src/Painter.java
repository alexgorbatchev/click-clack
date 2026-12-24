package com.alexgorbatchev.clickclack;

import static com.alexgorbatchev.clickclack.R.drawable.*;
import static java.lang.Math.*;

import android.content.res.Resources;
import android.graphics.*;

final class Painter {
  static final int TOYS = 8, BRASS = 0xff6b4c1c;
  static final int[] FRIENDS = {pal0, pal1, pal2, pal3};
  static final int[] BALLS = {redball, blueball, greenball, yellowball};
  static final int[] BELLS = {redbell, bluebell, greenbell};
  // Parts that cast their own shadow come first, because those take the longest to prepare.
  static final int[] RAISED = {
    leaf,
    lift_front,
    sb_fox,
    sb_bunny,
    sb_bear,
    sb_raccoon,
    sb_gong,
    sb_grip,
    sb_shaft,
    sb_tipred,
    sb_tipsun,
    sb_tipsky,
    lift_frame,
    cub_hook,
    cub_dial,
    cub_buttons,
    cub_maze,
    cub_arm,
    cub_eye,
    cub_strike,
    cub_knob,
    cub_slider,
    cub_hinge,
    rk_panel,
    rk_launch,
    rk_cover,
    boltknob,
    console,
    arm,
    signal,
    bellcap,
    knob,
    paddle,
    drop,
    cup
  };
  static final int[] FLAT = {
    friends,
    night,
    sb_back,
    sb_wheel,
    sb_gear,
    sb_arm,
    sb_pinion,
    sb_wheelshade,
    sb_armshade,
    sb_beadoff,
    sb_beadon,
    sb_redoff,
    sb_sunoff,
    sb_skyoff,
    sb_redon,
    sb_sunon,
    sb_skyon,
    pal0,
    pal1,
    pal2,
    pal3,
    lift_back,
    lift_cabin,
    lift_door,
    cub_frame,
    rk_frame,
    rk_ship,
    rk_flame,
    rk_planet,
    rk_pad,
    runway,
    trim,
    engine,
    coachblue,
    coachgreen,
    walnutwide
  };
  final int[] boltViews, keyViews, pullViews;
  final Door door;
  final Railway rail;
  final Marbles run;
  final SwitchboardArt switchboard;
  final LiftArt lift;
  final LatchesArt latches;
  final RocketArt rocket;
  final WallArt wall;
  final Hinged hinged;
  final Pieces pieces;
  final Paint p = new Paint(Paint.ANTI_ALIAS_FLAG | Paint.FILTER_BITMAP_FLAG);
  final Rect src = new Rect();
  final RectF dst = new RectF();
  final Path mask = new Path();
  final Shader goldGlow = halo(0xffffbe48),
      redGlow = halo(0xffff3730),
      greenGlow = halo(0xff80ff70);
  final Shader doorShadow =
      new LinearGradient(0, 0, 1, 0, 0x6c210b03, 0x00210b03, Shader.TileMode.CLAMP);
  Canvas c;

  Painter(Resources resources, Mechanisms[] toys) {
    door = (Door) toys[0];
    rail = (Railway) toys[1];
    run = (Marbles) toys[2];
    pieces = new Pieces(resources);
    boltViews = pieces.views("door_bolt");
    keyViews = pieces.views("door_key");
    pullViews = pieces.views("door_pull");
    hinged = new Hinged(pieces);
    switchboard = new SwitchboardArt(pieces, (Switchboard) toys[3]);
    lift = new LiftArt(pieces, (Lift) toys[4]);
    latches = new LatchesArt(pieces, hinged, (Latches) toys[5]);
    rocket = new RocketArt(pieces, (Rocket) toys[6]);
    wall = new WallArt(pieces, (Wall) toys[7]);
  }

  void prepare() {
    pieces.prepare(
        new int[][] {RAISED, RocketArt.RAISED, WallArt.RAISED},
        RocketArt.FLAT,
        WallArt.FLAT,
        boltViews,
        keyViews,
        pullViews,
        latches.hookViews,
        latches.dialViews,
        latches.pressViews,
        latches.slideViews,
        FLAT);
  }

  static Shader halo(int color) {
    return new RadialGradient(0, 0, 1, color, color & 0xffffff, Shader.TileMode.CLAMP);
  }

  void glow(Shader light, float x, float y, float radius, float opacity) {
    c.save();
    c.translate(x, y);
    c.scale(radius, radius);
    p.setStyle(Paint.Style.FILL);
    p.setShader(light);
    p.setAlpha(round(255 * opacity));
    c.drawCircle(0, 0, 1, p);
    p.setShader(null);
    p.setColor(Color.WHITE);
    c.restore();
  }

  void clip(float x, float y, float w, float h, float r) {
    mask.rewind();
    mask.addRoundRect(x, y, x + w, y + h, r, r, Path.Direction.CW);
    c.clipPath(mask);
  }

  void portrait(int index, float x, float y, float w, float h, float radius, float lift) {
    Bitmap photo = pieces.image(friends);
    int size = photo.getWidth() / 2, left = index % 2 * size, top = index / 2 * size;
    src.set(left, top, left + size, top + size);
    c.save();
    clip(x - w / 2, y - h / 2, w, h, radius);
    float half = max(w, h) / 2;
    dst.set(x - half, y - half - lift, x + half, y + half - lift);
    c.drawBitmap(photo, src, dst, p);
    c.restore();
  }

  void background(Canvas canvas, int w, int h, boolean dual, boolean asleep) {
    c = pieces.canvas = canvas;
    if (asleep) {
      float side = max(w * 1.28f, h * 1.32f);
      pieces.draw(night, (w - side) / 2, h - side, side, side);
      float r = min(w, h) * .18f;
      glow(goldGlow, w * .5f, h * .37f, 1.45f * r, .26f);
      pieces.raised(moon, w * .5f - r, h * .37f - r, 2 * r, 2 * r, .07f * r);
      return;
    }
    float width = dual ? w * .5f : w;
    int wood = width > .8f * h ? walnutwide : walnut;
    pieces.draw(wood, 0, 0, width, h);
    if (dual) pieces.draw(wood, width, 0, width, h);
  }

  void draw(int board, Shelf shelf, boolean withGear, boolean asleep, float progress) {
    if (!asleep) {
      if (board == 0) drawDoor();
      if (board == 1) drawRail();
      if (board == 2) drawRun();
      if (board == 3) switchboard.draw(c);
      if (board == 4) lift.draw(c);
      if (board == 5) latches.draw(c);
      if (board == 6) rocket.draw(c);
      if (board == 7) wall.draw(c);
      for (int i = 0; i < TOYS; i++) {
        c.save();
        c.translate(shelf.x(i), shelf.y(i));
        c.scale(shelf.size, shelf.size);
        pieces.raised(i == board ? active : idle, -47, -44, 94, 88, 4);
        icon(i);
        c.restore();
      }
      if (!withGear) pieces.draw(stud, shelf.x(TOYS) - 12, shelf.y(TOYS) - 12, 24, 24);
    }
    if (withGear) {
      c.save();
      c.translate(shelf.x(TOYS), shelf.y(TOYS));
      c.scale(shelf.size / .8f, shelf.size / .8f);
      c.save();
      c.rotate(progress * 60);
      pieces.raised(cog, -32, -32, 64, 64, 4);
      c.restore();
      if (progress > 0) {
        p.setStyle(Paint.Style.STROKE);
        p.setStrokeCap(Paint.Cap.ROUND);
        p.setColor(0xffffd56a);
        p.setStrokeWidth(5);
        c.drawArc(-33, -33, 33, 33, -90, 360 * progress, false, p);
        p.setStyle(Paint.Style.FILL);
        p.setColor(Color.WHITE);
      }
      c.restore();
    }
  }

  private void icon(int toy) {
    if (toy == 0) {
      clip(-30, -35, 60, 60, 30);
      pieces.draw(fox, -31, -36, 62, 62);
    } else if (toy == 1) {
      c.translate(-36, -31);
      c.scale(.295f, .295f);
      loco(0, 0);
    } else if (toy == 2) {
      marble(0, -15, 5, 15);
      marble(1, 15, 5, 15);
      marble(2, 0, -18, 15);
    } else if (toy == 3) {
      switchboard.icon(c, 0, -5);
    } else if (toy == 4) {
      pieces.raised(icon_lift, -31, -37, 62, 65, 3);
    } else if (toy == 5) {
      pieces.raised(icon_latch, -30, -39, 60, 69, 3);
    } else if (toy == 6) {
      c.rotate(24, 0, -5);
      pieces.draw(rk_ship, -21, -40, 42, 71);
    } else {
      wall.icon();
    }
  }

  void drawDoor() {
    float t = Mechanisms.clamp(door.swing.value);
    pieces.draw(doorframe, 0, 0, 400, 676);
    float reveal = Mechanisms.clamp((t - .18f) * 1.45f);
    reveal = reveal * reveal * (3 - 2 * reveal);
    float hop = abs((float) sin(door.peek * 19)) * door.peek * 14;
    if (reveal > 0) {
      for (int i = -1; i <= 1; i++) {
        float size = (i == 0 ? 49 : 34) * reveal;
        float y = 74 + abs(i) * 6;
        pieces.raised(star, 200 + i * 59 - size / 2, y - size / 2, size, size, 4);
      }
    }
    // The animal climbs down from the window to the shelf while the door hides its feet, and leans
    // out past the edge of the open door.
    float down = Mechanisms.clamp((t - .1f) * 1.7f);
    down = down * down * (3 - 2 * down);
    pieces.friend(door.friend, 200 + 36 * down, 283 + 156 * down - hop, 234 + 30 * down);

    hinged.set(t, 27, 60, 200, 338, 3100);
    float open = hinged.open();
    // As the door turns toward us its shadow spreads across the recess.
    c.save();
    clip(23, 22, 354, 630, 23);
    c.translate(hinged.x(379, 0), 0);
    c.scale(16 + 112 * open, 1);
    p.setShader(doorShadow);
    p.setAlpha(round(255 * open));
    c.drawRect(-32, 0, 1, 676, p);
    p.setShader(null);
    p.setAlpha(255);
    c.restore();

    float jiggle = (float) sin(door.shake * 61) * door.shake * 9;
    boolean shut = door.key.target > .04f;
    float x = 89 + 106 * door.bolt.value + jiggle, lift = door.pull.value;
    float turn = 90 * door.key.value + (shut ? jiggle : 0), grip = 478 - 5 * lift;
    hinged.shadow(leaf, 21, 21, 358, 638, -10, 5);
    hinged.part(leaf, 21, 21, 358, 638, -10, 13, 0xff045750);
    for (int y = 98; y <= 578; y += 480) hinged.strap(strap, y - 60, 47, 120, 13);
    pieces.raised(hinge, -5, 35, 62, 132, 4);
    pieces.raised(hinge, -5, 515, 62, 132, 4);
    hinged.shadow(shut ? locked : unlocked, 96, 440, 40, 40, 14, 3);
    hinged.part(shut ? locked : unlocked, 96, 440, 40, 40, 14, 22, BRASS);
    hinged.rotate(turn, 116, 545);
    hinged.shadow(key, 44, 496, 150, 106, 13, 8);
    hinged.rotate(0, 0, 0);
    hinged.shadow(boltrod, x - 48, 347, 240, 50, 13, 9);
    hinged.shadow(boltknob, x - 47, 328, 86, 86, 13, 9);
    hinged.shadow(sleeve, 222, 311, 102, 126, 13, 4);
    hinged.shadow(pull, 168 + jiggle, grip, 212, 138, 13, 11 + lift * 6);
    // The door only turns once the bolt and key are open, so their views show them that way. The
    // movable parts fade into those views over the first few degrees.
    int turned = round(255 * Mechanisms.clamp(open * 12));
    if (turned < 255) {
      hinged.rotate(turn, 116, 545);
      hinged.part(key, 44, 496, 150, 106, 26, 52, 0xff083f78);
      hinged.part(boltrod, x - 48, 347, 240, 50, 13, 54, BRASS);
      hinged.ball(boltknob, x - 4, 371, 86, 55);
      hinged.part(sleeve, 222, 311, 102, 126, 13, 62, BRASS);
      hinged.part(pull, 168 + jiggle, grip, 212, 138, 16, 52, 0xffa8680c);
    }
    if (turned > 0) {
      float raise = 521 - 5 * lift;
      hinged.view(keyViews, 60, 178, 511, 579, 13, 32, turned);
      hinged.view(boltViews, 38, 302, 319, 423, 13, 88, turned);
      hinged.view(pullViews, 193, 345, raise - 26, raise + 60, 13, 66, turned);
    }
    pieces.raised(keeper, 330, 288, 86, 176, 5);
  }

  void loco(float rotation, float bob) {
    pieces.draw(engine, -4, bob, 264, 184);
    for (int x = 66; x <= 198; x += 66) {
      c.save();
      c.rotate(rotation, x, 151);
      pieces.draw(wheel, x - 32, 119, 64, 64);
      c.restore();
    }
    float a = (float) toRadians(rotation);
    pieces.raised(rod, 56 - 11 * (float) sin(a), 141 + 11 * (float) cos(a), 152, 20, 2);
  }

  void train(float x) {
    float speed = rail.speed / 126;
    float rotation = -rail.travel * 180 / ((float) PI * 30);
    float bob = (float) sin(rail.travel / 15) * 1.35f * abs(speed);
    bob -= rail.whistle * 3 * (float) sin((.86f - rail.whistle) * 27);
    c.save();
    c.translate(x, 137);
    if (x < 400 && x > -280) {
      for (int i = 5; i >= 0; i--) {
        float t = (rail.steam + i) / 6;
        float size = 23 + 46 * t + rail.whistle * 17;
        float dx = 60 + t * (56 + 50 * speed) + 4 * (float) sin(t * 17);
        float dy = 17 - t * (118 + rail.whistle * 24);
        pieces.draw(
            puff, dx - size * .5f, dy - size * .5f, size, size * .87f, round(250 * (1 - t * t)));
      }
      loco(rotation, bob);
      glow(goldGlow, 32, 84 + bob, 41, .46f + rail.whistle * .45f);
    }
    for (int j = 0; j < 2; j++) {
      int start = 257 + 201 * j;
      if (x + start > 420 || x + start < -203) continue;
      float y = 27 + (float) sin(rail.travel / 19 + j) * abs(speed) * 1.5f;
      pieces.draw(j == 0 ? coachblue : coachgreen, start - 20, y + 25, 220, 116);
      portrait(1 + j, start + 90, y + 84, 42, 46, 9, 0);
      for (int k = 0; k < 2; k++) {
        int cx = start + 31 + k * 118;
        c.save();
        c.rotate(rotation * 64 / 46, cx, 159);
        pieces.draw(wheel, cx - 23, 136, 46, 46);
        c.restore();
      }
    }
    c.restore();
  }

  void drawRail() {
    c.save();
    clip(2, 1, 396, 510, 31);
    pieces.draw(night, 0, 0, 400, 426);
    pieces.raised(track, 0, 310, 400, 45, 5);
    float origin = 138 - rail.travel;
    train(origin);
    if (origin + Railway.PERIOD < 405) train(origin + Railway.PERIOD);
    pieces.draw(trim, 0, 0, 400, 676);
    pieces.raised(signal, 0, 20, 127, 413, 6);
    pieces.draw(rail.running ? redoff : stop, 12, 136, 44, 44);
    pieces.draw(rail.running ? go : greenoff, 68, 136, 44, 44);
    glow(rail.running ? greenGlow : redGlow, rail.running ? 90 : 34, 158, 43, .46f);
    c.save();
    c.rotate(rail.armAngle(), Railway.HINGE_X, Railway.HINGE_Y);
    pieces.raised(arm, Railway.HINGE_X - 10, Railway.HINGE_Y - 19, 332, 38, 9);
    c.restore();
    pieces.raised(pivot, Railway.HINGE_X - 28, Railway.HINGE_Y - 28, 56, 56, 5);
    c.restore();
    pieces.raised(console, 0, 412, 400, 264, 5);
    float cy = 480 + rail.lever.value * 124;
    float rodLength = abs(cy - 542) + 38;
    pieces.draw(lever, 78, (cy + 542 - rodLength) / 2, 34, rodLength);
    pieces.raised(knob, 51, cy - 44, 88, 88, 10);
    float down = rail.button.value;
    float y = 536 + down * 7;
    float size = 1 - .049f * down;
    c.save();
    c.translate(269, y);
    c.scale(size, size);
    pieces.raised(bellcap, -80, -80, 160, 168, 8 - down * 5);
    c.rotate(rail.ring * 24 * (float) sin(rail.ring * 34));
    pieces.raised(bellmark, -38, -43, 76, 85, 4);
    c.restore();
    if (rail.ring > 0) {
      float t = rail.ring / .86f;
      for (int i = 0; i < 2; i++) {
        float r = 8 + 14 * t;
        float x = 269 + (i == 0 ? -1 : 1) * (81 + (1 - t) * 22);
        float sy = 495 - 38 * (1 - t);
        pieces.draw(star, x - r / 2, sy - r / 2, r, r, (int) (255 * t));
      }
    }
  }

  void marble(int color, float x, float y, float radius) {
    float r = radius * 19 / 18;
    pieces.raised(BALLS[color], x - r, y - r, 2 * r, 2 * r, r * .24f);
  }

  void drawRun() {
    pieces.draw(runway, 0, 0, 400, 676);
    c.save();
    clip(39, 36, 48, 85, 5);
    for (int i = 0; i < 4; i++) {
      marble((run.nextColor + i) % 4, 63, 112 - 34 * i - 34 * run.feed / .22f, 17);
    }
    c.restore();
    pieces.raised(chute, 28, 25, 70, 109, 3);
    float y = 74 + 6 * run.button.value;
    pieces.raised(drop, 122, y - 37, 204, 80, 8 - run.button.value * 5);
    marble(run.nextColor, 182, y, 18);
    c.save();
    c.rotate(run.angle, 198, 287);
    pieces.raised(paddle, 129, 218, 138, 138, 7);
    c.restore();
    pieces.raised(pivot, 177, 266, 42, 42, 3);
    c.save();
    c.rotate(-86 * run.gate.value, 291, 156);
    pieces.raised(gate, 267, 132, 48, 90, 4);
    c.restore();
    marble(run.gate.target == 1 ? 2 : 0, 291, 156, 19);
    for (int i = 0; i < 3; i++) {
      float x = Marbles.BELL_X[i], top = 424 + i * 18;
      Mechanisms.Spring shell = run.bells[i];
      float strength = Mechanisms.clamp((abs(shell.speed) + 16 * abs(shell.value)) / 690);
      if (strength > .02f) glow(goldGlow, x, top + 28, 60, .62f * strength);
      c.save();
      c.rotate(-run.clappers[i].value, x, top);
      pieces.raised(clapper, x - 10, top - 2, 20, 52, 3);
      c.restore();
      c.save();
      c.rotate(-shell.value, x, top);
      pieces.raised(BELLS[i], x - 29, top - 12, 58, 52, 5);
      c.restore();
    }
    for (int i = 0; i < 4; i++) {
      int x = 63 + i * 54;
      if (i == run.nextColor) {
        p.setStyle(Paint.Style.STROKE);
        p.setColor(0xffffe496);
        p.setStrokeWidth(4);
        c.drawCircle(x, 594, 23, p);
        p.setStyle(Paint.Style.FILL);
        p.setColor(Color.WHITE);
      }
      marble(i, x, 594, i == run.nextColor ? 21 : 18);
    }
    for (Marbles.Ball ball : run.balls) {
      float x = ball.x(), cy = ball.y();
      marble(ball.color, x, cy, 18);
      c.save();
      c.rotate(ball.rotation, x, cy);
      pieces.draw(star, x + 3, cy - 5, 10, 10, 222);
      c.restore();
    }
    pieces.raised(cup, 272, 562 + run.cup.value, 116, 78, 6);
    if (run.sparkle > 0) {
      float t = 1 - run.sparkle / .58f;
      for (int i = -2; i <= 2; i++) {
        float r = 18 - 8 * t;
        float x = 330 + i * (9 + 21 * t), cy = 571 - (float) sin(t * 2.35f) * (84 - 12 * abs(i));
        pieces.draw(star, x - r / 2, cy - r / 2, r, r, (int) (255 * (1 - t * t)));
      }
    }
  }
}
