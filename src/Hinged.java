package com.alexgorbatchev.clickclack;

import static java.lang.Math.*;

import android.graphics.*;

// Turns flat parts about an upright hinge. Every part sits at its own height above the door, so
// hardware leans over the wood as the door opens and lies exactly in place when it is shut.
final class Hinged {
  // Stop short of edge on, where hardware loses its face and shows only its sides.
  static final float WIDEST = (float) toRadians(79);
  static final int VIEWS = 28;
  private final Pieces pieces;
  private final Matrix matrix = new Matrix();
  private final float[] flat = new float[8], seen = new float[8], exact = new float[9];
  private float pinX, pinZ, eyeX, eyeY, distance, sin, cos;
  private float angle, pivotX, pivotY;

  Hinged(Pieces pieces) {
    this.pieces = pieces;
  }

  void set(float open, float pinX, float pinZ, float eyeX, float eyeY, float distance) {
    sin = (float) sin(open * WIDEST);
    cos = (float) cos(open * WIDEST);
    this.pinX = pinX;
    this.pinZ = pinZ;
    this.eyeX = eyeX;
    this.eyeY = eyeY;
    this.distance = distance;
  }

  float open() {
    return sin;
  }

  // Perspective grows with the turn, from none at all on the closed door.
  float grow(float x, float z) {
    return distance / (distance - sin * ((x - pinX) * sin + (z - pinZ) * cos + pinZ));
  }

  float x(float x, float z) {
    return eyeX + (pinX + (x - pinX) * cos - (z - pinZ) * sin - eyeX) * grow(x, z);
  }

  float y(float x, float y, float z) {
    return eyeY + (y - eyeY) * grow(x, z);
  }

  private void corner(int i, float u, float v, float x, float y, float z) {
    flat[2 * i] = u;
    flat[2 * i + 1] = v;
    seen[2 * i] = x(x, z);
    seen[2 * i + 1] = y(x, y, z);
  }

  // The projection of a plane at this height.
  private void turn(float z) {
    float bend = sin * sin;
    float depth = distance - sin * (pinZ + (z - pinZ) * cos - pinX * sin);
    float across = pinX - pinX * cos - (z - pinZ) * sin - eyeX;
    exact[0] = (distance * cos - eyeX * bend) / depth;
    exact[1] = 0;
    exact[2] = eyeX + distance * across / depth;
    exact[3] = -eyeY * bend / depth;
    exact[4] = distance / depth;
    exact[5] = eyeY - eyeY * distance / depth;
    exact[6] = -bend / depth;
    exact[7] = 0;
    exact[8] = 1;
    matrix.setValues(exact);
    pieces.canvas.concat(matrix);
  }

  // The next part and its shadow turn about this point on the face of the door.
  void rotate(float angle, float x, float y) {
    this.angle = angle;
    pivotX = x;
    pivotY = y;
  }

  void shadow(int id, float x, float y, float w, float h, float z, float lift) {
    Canvas c = pieces.canvas;
    c.save();
    turn(z);
    c.rotate(angle, pivotX, pivotY);
    pieces.shadow(id, x, y, w, h, lift);
    c.restore();
  }

  // Stacked silhouettes in the edge colour give the part its thickness. Seen face on they hide
  // behind the front.
  void part(int id, float x, float y, float w, float h, float back, float front, int edge) {
    Canvas c = pieces.canvas;
    // Set the layers whole pixels apart. Any other spacing catches the tip of a narrow outline on
    // some columns and misses it on others, which leaves teeth along the edge. A wide door has
    // straight sides and can take larger steps.
    float middle = x + w / 2, pixels = (x(middle, back) - x(middle, front)) * pieces.scale;
    int layers = max(0, round(pixels / (h > 250 && cos > .4f ? 3 : 1)));
    float bright = 1 - .2f * sin;
    for (int i = 0; i <= layers; i++) {
      float z = layers == 0 ? front : back + (front - back) * i / layers;
      c.save();
      turn(z);
      c.rotate(angle, pivotX, pivotY);
      if (i < layers) pieces.edge(id, x, y, w, h, edge, h <= 250 && abs(angle) < 45);
      else {
        pieces.light(bright);
        pieces.draw(id, x, y, w, h);
      }
      c.restore();
    }
    pieces.light(1);
    angle = 0;
  }

  // Round hardware is rendered from its model at evenly spaced angles. The nearest view is
  // stretched to the exact angle, by placing the two edges that bound it at every angle.
  void view(int[] views, float x0, float x1, float y0, float y1, float z, float high, int alpha) {
    float middle = (x0 + x1) / 2, left = x(x0, z + high), right = x(x1, z);
    float top = y(middle, y0, z + high / 2), bottom = y(middle, y1, z + high / 2);
    int nearest = round((float) atan2(sin, cos) / WIDEST * (VIEWS - 1));
    pieces.draw(views[nearest], left, top, right - left, bottom - top, alpha);
  }

  // A ball looks round from every side.
  void ball(int id, float x, float y, float size, float z) {
    float s = size * grow(x, z);
    pieces.light(1 - .1f * sin);
    pieces.draw(id, x(x, z) - s / 2, y(x, y, z) - s / 2, s, s);
    pieces.light(1);
  }

  // The hinge arm runs back from the pin to the door, so it only shows once the door has turned.
  void strap(int id, float y, float w, float h, float front) {
    if (sin < .02f) return;
    Canvas c = pieces.canvas;
    corner(0, 0, 0, pinX, y, pinZ);
    corner(1, w, 0, pinX, y, front);
    corner(2, w, h, pinX, y + h, front);
    corner(3, 0, h, pinX, y + h, pinZ);
    if (!matrix.setPolyToPoly(flat, 0, seen, 0, 4)) return;
    c.save();
    c.concat(matrix);
    pieces.light(.6f + .4f * sin);
    pieces.draw(id, 0, 0, w, h);
    pieces.light(1);
    c.restore();
  }
}
