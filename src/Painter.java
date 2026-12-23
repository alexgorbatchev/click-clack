package com.alexgorbatchev.clickclack;

import static java.lang.Math.*;

import android.content.res.Resources;
import android.graphics.*;
import java.util.Random;

final class Painter {
  static final int CREAM = 0xffffe6ab,
      GOLD = 0xffffb326,
      RED = 0xffef3926,
      BLUE = 0xff278ed7,
      DARK = 0xff142937,
      TEAL = 0xff079790,
      GREEN = 0xff76c851,
      SHADOW = 0x660e0b0a;
  static final int[] COLORS = {RED, BLUE, GREEN, GOLD};
  final Mechanisms m;
  final Bitmap friends, night, grain;
  final Paint p = new Paint(Paint.ANTI_ALIAS_FLAG | Paint.FILTER_BITMAP_FLAG);
  Canvas c;

  Painter(Resources resources, Mechanisms state) {
    m = state;
    friends = BitmapFactory.decodeResource(resources, R.drawable.friends);
    night = BitmapFactory.decodeResource(resources, R.drawable.night);
    grain = Bitmap.createBitmap(800, 1360, Bitmap.Config.ARGB_8888);
    Canvas texture = new Canvas(grain);
    Random random = new Random(4);
    for (int i = 0; i < 7500; i++) {
      float x = random.nextFloat() * 800, y = random.nextFloat() * 1600 - 300;
      p.setColor(random.nextBoolean() ? 0x0bffffff : 0x09000000);
      p.setStrokeWidth(random.nextFloat() * 2);
      texture.drawLine(x, y, x + random.nextFloat() * 2, y + random.nextFloat() * 350, p);
    }
  }

  int tint(int color, float amount) {
    int goal = amount < 0 ? 0 : 255;
    float f = abs(amount);
    return Color.rgb(
        (int) (Color.red(color) * (1 - f) + goal * f),
        (int) (Color.green(color) * (1 - f) + goal * f),
        (int) (Color.blue(color) * (1 - f) + goal * f));
  }

  void ink(int color) {
    p.setShader(null);
    p.setColor(color);
    p.setStyle(Paint.Style.FILL);
  }

  void box(float x, float y, float w, float h, float r, int color) {
    ink(color);
    c.drawRoundRect(x, y, x + w, y + h, r, r, p);
  }

  void dot(float x, float y, float r, int color) {
    ink(color);
    c.drawCircle(x, y, r, p);
  }

  void line(float x, float y, float u, float v, float width, int color) {
    ink(color);
    p.setStrokeWidth(width);
    p.setStrokeCap(Paint.Cap.ROUND);
    c.drawLine(x, y, u, v, p);
  }

  void block(float x, float y, float w, float h, float r, int color) {
    float d = min(7, h * .12f);
    box(x + 1, y + d + 3, w, h, r, SHADOW);
    box(x, y + d, w, h, r, tint(color, -.46f));
    box(x, y, w, h, r, tint(color, .52f));
    p.setShader(
        new LinearGradient(
            x,
            y,
            x + 3,
            y + h,
            new int[] {tint(color, .22f), color, tint(color, -.18f)},
            null,
            Shader.TileMode.CLAMP));
    c.drawRoundRect(x + 1, y + 2, x + w - 1, y + h, r, r, p);
    p.setShader(null);
  }

  void ball(float x, float y, float r, int color) {
    dot(x + 1, y + 4, r + 1, SHADOW);
    ink(color);
    p.setShader(
        new RadialGradient(
            x - r * .35f,
            y - r * .45f,
            r * 1.55f,
            new int[] {tint(color, .48f), color, tint(color, -.53f)},
            new float[] {0, .47f, 1},
            Shader.TileMode.CLAMP));
    c.drawCircle(x, y, r, p);
    dot(x - r * .36f, y - r * .47f, r * .14f, 0x95ffffff);
  }

  void brass(float x, float y, float w, float h, float r) {
    box(x + 1, y + 4, w, h, r, SHADOW);
    box(x, y, w, h, r, 0xff82460f);
    p.setShader(
        new LinearGradient(
            x,
            y,
            x,
            y + h,
            new int[] {0xffb96b20, 0xffffedb0, 0xffe9a535, 0xffa35a17, 0xffffce65},
            new float[] {0, .2f, .5f, .85f, 1},
            Shader.TileMode.CLAMP));
    c.drawRoundRect(x + 1, y + 1, x + w - 1, y + h - 1, r, r, p);
    p.setShader(null);
  }

  void screw(float x, float y) {
    ball(x, y, 7, GOLD);
    line(x - 3, y + 2, x + 3, y - 2, 2, 0xff97541d);
  }

  void wood() {
    ink(Color.WHITE);
    c.drawBitmap(grain, null, new RectF(0, 0, 400, 680), p);
  }

  void portrait(int index, float x, float y, float r) {
    int size = friends.getWidth() / 2, u = index % 2 * size, v = index / 2 * size;
    c.save();
    Path mask = new Path();
    mask.addCircle(x, y, r, Path.Direction.CW);
    c.clipPath(mask);
    ink(Color.WHITE);
    c.drawBitmap(
        friends, new Rect(u, v, u + size, v + size), new RectF(x - r, y - r, x + r, y + r), p);
    c.restore();
  }

  void draw(Canvas canvas, boolean asleep, float progress) {
    c = canvas;
    if (asleep) {
      ink(Color.WHITE);
      c.drawBitmap(night, null, new RectF(-160, 0, 600, 760), p);
      dot(200, 319, 94, DARK);
      dot(200, 319, 77, CREAM);
      dot(228, 292, 69, DARK);
    } else {
      if (m.board == 0) door();
      else if (m.board == 1) railway();
      else marbles();
      for (int i = 0; i < 3; i++) {
        float x = 53 + i * 103;
        boolean active = i == m.board;
        block(x - 45, 688, 90, 69, 19, active ? GOLD : 0xff375567);
        if (i == 0) portrait(0, x, 723, 27);
        if (i == 1) {
          c.save();
          c.translate(x - 33, 696);
          c.scale(.315f, .315f);
          engine();
          c.restore();
        }
        if (i == 2) {
          ball(x - 14, 734, 13, RED);
          ball(x + 14, 734, 13, BLUE);
          ball(x, 710, 13, GREEN);
        }
      }
    }
    float x = 355, y = 723;
    dot(x, y, 29, DARK);
    for (int i = 0; i < 8; i++) {
      c.save();
      c.rotate(i * 45, x, y);
      box(x - 4, y - 20, 8, 12, 2, 0xffaac1c5);
      c.restore();
    }
    dot(x, y, 16, 0xffaac1c5);
    dot(x, y, 8, DARK);
    if (progress > 0) {
      ink(GOLD);
      p.setStyle(Paint.Style.STROKE);
      p.setStrokeWidth(5);
      c.drawArc(x - 30, y - 30, x + 30, y + 30, -90, 360 * progress, false, p);
    }
  }

  void door() {
    block(1, 2, 398, 666, 32, 0xff015652);
    block(21, 20, 358, 627, 26, 0xff713f25);
    if (m.door > 0) {
      portrait(m.friend, 200, 298, 171);
      block(85, 496, 230, 88, 26, TEAL);
      brass(114, 522, 173, 39, 18);
      for (int x : new int[] {176, 205}) {
        line(x, 531, x + 11, 541, 6, 0xff774519);
        line(x, 551, x + 11, 541, 6, 0xff774519);
      }
    }
    c.save();
    if (m.door < .97f) {
      float angle = m.door * (float) PI / 2;
      float far = 20 + 349 * (float) cos(angle), lift = 41 * (float) sin(angle);
      Matrix hinge = new Matrix();
      hinge.setPolyToPoly(
          new float[] {20, 16, 369, 16, 369, 653, 20, 653},
          0,
          new float[] {20, 16, far, 16 - lift, far, 653 + lift, 20, 653},
          0,
          4);
      c.concat(hinge);
      block(19, 16, 350, 637, 25, TEAL);
      wood();
      brass(66, 34, 256, 256, 128);
      dot(194, 162, 112, 0xff6a3616);
      dot(194, 162, 106, DARK);
      if (m.door < .28f) {
        portrait(m.friend, 194, 162, 106 + 4 * (float) sin(m.bounce * 15));
        dot(194, 162, 107, Color.argb((int) (m.door * 900), 20, 41, 55));
      }
      for (int i = 0; i < 4; i++)
        screw(194 + (float) cos(i * PI / 2) * 119, 162 + (float) sin(i * PI / 2) * 119);
      float jiggle = sinShake();
      block(49, 319, 287, 111, 16, 0xffd4902a);
      for (int x : new int[] {66, 318}) for (int y : new int[] {335, 414}) screw(x, y);
      float boltX = 29 + 135 * m.bolt + jiggle;
      box(59, 354, 244, 43, 19, 0xff643313);
      brass(boltX - 16, 355, 221, 41, 14);
      brass(229, 338, 45, 76, 11);
      ball(boltX + 24, 374, 40, RED);
      float turn = m.key * 90 + (m.bolt <= .04f ? jiggle : 0);
      ball(102, 543, 63, GOLD);
      dot(102, 543, 48, 0xff623313);
      dot(102, 543, 40, 0xffd88922);
      c.save();
      c.rotate(turn, 102, 543);
      block(54, 530, 88, 23, 8, BLUE);
      ball(130, 542, 27, BLUE);
      dot(130, 542, 12, 0xff54371b);
      box(56, 516, 10, 21, 3, BLUE);
      box(73, 521, 9, 16, 3, BLUE);
      c.restore();
      boolean locked = m.key > .04f;
      float lx = 102 + (locked ? jiggle : 0);
      dot(lx, 465, 18, DARK);
      int status = locked ? CREAM : 0xff9bee63;
      box(lx - 7, 454, 14, 14, 7, status);
      box(lx - 4, 457, 8, 10, 4, DARK);
      if (!locked) box(lx + 2, 461, 6, 6, 1, DARK);
      box(lx - 9, locked ? 463 : 466, 18, 10, 3, status);
      c.translate(jiggle, 0);
      for (int x : new int[] {209, 313}) {
        ball(x, 512, 26, GOLD);
        line(x, 512, x, 561, 36, 0xffa95c10);
      }
      line(209, 560, 313, 560, 41, 0xffa95c10);
      line(209, 512, 209, 554, 34, GOLD);
      line(313, 512, 313, 554, 34, GOLD);
      line(209, 554, 313, 554, 34, GOLD);
      line(211, 545, 311, 545, 5, 0xffffdb69);
    } else block(14, 15, 22, 634, 6, TEAL);
    c.restore();
    for (int y : new int[] {85, 472}) {
      brass(2, y + 10, 43, 79, 8);
      brass(6, y, 21, 101, 8);
      screw(35, y + 30);
      screw(35, y + 68);
    }
    brass(354, 332, 43, 84, 10);
    screw(376, 344);
    screw(376, 404);
    brass(355, 355, 42, 41, 5);
  }

  float sinShake() {
    return (float) sin(m.shake * 65) * m.shake * 12;
  }

  void engine() {
    block(127, 17, 73, 103, 10, RED);
    block(117, 7, 94, 18, 8, 0xffb1211d);
    block(140, 32, 45, 49, 8, DARK);
    box(145, 37, 35, 39, 5, CREAM);
    block(36, 30, 26, 51, 6, DARK);
    brass(29, 23, 40, 16, 6);
    ball(95, 62, 21, GOLD);
    block(15, 59, 121, 61, 24, RED);
    for (int x : new int[] {43, 112}) brass(x, 59, 9, 60, 4);
    block(5, 113, 204, 15, 6, DARK);
    ball(18, 81, 17, GOLD);
    dot(18, 80, 12, 0xfffff7c1);
    for (int x : new int[] {42, 102, 162}) {
      dot(x, 134, 30, DARK);
      ball(x, 134, 24, RED);
      c.save();
      c.rotate(-m.travel * 1.91f, x, 134);
      for (int i = 0; i < 3; i++) {
        c.rotate(60, x, 134);
        line(x - 19, 134, x + 19, 134, 4, 0xff93201a);
      }
      c.restore();
    }
    float dx = (float) cos(m.travel / 30) * 11, dy = -(float) sin(m.travel / 30) * 11;
    brass(34 + dx, 127 + dy, 136, 14, 7);
  }

  void railway() {
    c.save();
    Path clip = new Path();
    clip.addRoundRect(0, 0, 400, 455, 24, 24, Path.Direction.CW);
    c.clipPath(clip);
    ink(Color.WHITE);
    c.drawBitmap(night, null, new RectF(0, 0, 400, 430), p);
    for (int i = -10; i < 415; i += 33) block(i, 327, 23, 31, 3, 0xffad713b);
    brass(-5, 329, 410, 13, 3);
    for (int j = 0; j < 2; j++) {
      float offset = 152 - m.travel + 860 * j;
      c.save();
      c.translate(offset, 165);
      engine();
      for (int i = 0; i < 2; i++) {
        int x = 220 + i * 205;
        block(x, 49, 194, 77, 9, i == 0 ? BLUE : GREEN);
        block(x - 5, 42, 204, 15, 6, GOLD);
        for (int k = 0; k < 4; k++) box(x + 11 + k * 46, 66, 33, 35, 6, CREAM);
        for (int k : new int[] {34, 157}) {
          dot(x + k, 141, 23, DARK);
          ball(x + k, 141, 14, GOLD);
        }
      }
      for (int i = 0; i < 5; i++) {
        float t = (i + (m.travel % 28) / 28) / 5;
        dot(
            49 + t * 82,
            15 - t * 117 - m.whistle * 16,
            8 + t * 20,
            (int) (210 * (1 - t)) << 24 | 0xfff0d5);
      }
      c.restore();
    }
    block(43, 55, 28, 350, 7, 0xffca8438);
    for (int angle : new int[] {35, -35}) {
      c.save();
      c.rotate(angle, 57, 77);
      block(0, 68, 114, 17, 5, CREAM);
      box(4, 70, 22, 13, 2, RED);
      box(88, 70, 22, 13, 2, RED);
      c.restore();
    }
    block(4, 123, 111, 69, 31, DARK);
    ball(33, 157, 23, m.running ? 0xff6c2625 : RED);
    ball(86, 157, 23, m.running ? 0xff6aea63 : 0xff245943);
    c.save();
    c.rotate(-60 * (1 - m.lever), 57, 385);
    block(44, 372, 334, 25, 9, CREAM);
    for (int i = 82; i < 348; i += 58) box(i, 373, 28, 23, 1, RED);
    c.restore();
    ball(57, 385, 27, GOLD);
    c.restore();
    block(2, 421, 396, 246, 26, 0xff284965);
    c.save();
    c.clipRect(6, 428, 394, 660);
    wood();
    c.restore();
    block(31, 444, 118, 195, 28, DARK);
    box(71, 456, 38, 175, 19, 0xff061323);
    float y = 478 + m.lever * 135;
    line(90, 550, 90, y, 24, 0xffbd7020);
    line(85, 550, 85, y, 6, CREAM);
    ball(90, y, 46, GOLD);
    ball(275, 544, 101, DARK);
    brass(186, 455, 178, 178, 89);
    float by = m.bell > .25f ? 550 : 538;
    ball(275, by, 79, RED);
    c.save();
    c.rotate((float) sin(m.bell * 42) * m.bell * 28, 275, by);
    dot(275, by + 29, 11, CREAM);
    dot(275, by - 34, 8, CREAM);
    box(248, by - 32, 54, 57, 26, CREAM);
    box(248, by - 5, 54, 24, 6, CREAM);
    line(242, by + 18, 308, by + 18, 11, CREAM);
    c.restore();
  }

  void marbles() {
    block(2, 3, 396, 665, 29, 0xffefa545);
    block(17, 18, 366, 632, 22, 0xffffd48b);
    wood();
    for (int i : new int[] {0, 2, 4}) {
      float x = Mechanisms.X[i],
          y = Mechanisms.Y[i] + 21,
          u = Mechanisms.X[i + 1],
          v = Mechanisms.Y[i + 1] + 21;
      line(x, y + 6, u, v + 6, 22, SHADOW);
      line(x, y, u, v, 21, 0xff874622);
      line(x, y - 4, u, v - 4, 16, TEAL);
      line(x, y - 9, u, v - 9, 3, 0xff98f8da);
      screw(x, y);
      screw(u, v);
    }
    block(31, 39, 78, 79, 15, DARK);
    for (int i = 0; i < 3; i++) ball(69, 50 + 29 * i, 17, COLORS[(m.nextColor + 2 - i) % 4]);
    block(130, 39, 218, 81, 32, 0xffad621d);
    c.save();
    c.translate(0, m.dispenser > 0 ? 6 : 0);
    block(135, 39, 208, 72, 29, RED);
    ball(193, 76, 20, COLORS[m.nextColor % 4]);
    line(269, 54, 269, 93, 10, CREAM);
    line(249, 75, 269, 94, 10, CREAM);
    line(289, 75, 269, 94, 10, CREAM);
    c.restore();
    c.save();
    c.rotate(m.wheel, 200, 293);
    for (int i = 0; i < 6; i++) {
      c.rotate(60, 200, 293);
      block(187, 225, 26, 68, 12, i % 2 == 0 ? BLUE : RED);
    }
    c.restore();
    ball(200, 293, 23, GOLD);
    screw(200, 293);
    c.save();
    c.rotate(-100 * m.gateLift, 298, 159);
    block(287, 145, 22, 64, 9, DARK);
    c.restore();
    ball(298, 159, 26, m.gate ? GREEN : RED);
    for (Mechanisms.Marble b : m.balls) ball(b.x(), b.y(), 17, COLORS[b.color]);
    block(284, 577, 91, 56, 20, BLUE);
    brass(275, 569, 109, 19, 8);
    if (m.bounce > 0)
      for (int i = -2; i <= 2; i++)
        dot(333 + i * 20, 567 - (.4f - m.bounce) * 170 + i * i * 5, 6, COLORS[(i + 2) % 4]);
    block(44, 550, 190, 74, 33, TEAL);
    dot(79 + m.nextColor * 40, 585, 20, Color.WHITE);
    for (int i = 0; i < 4; i++) ball(79 + i * 40, 585, 16, COLORS[i]);
  }
}
