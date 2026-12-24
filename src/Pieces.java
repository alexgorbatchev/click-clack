package com.alexgorbatchev.clickclack;

import android.content.res.Resources;
import android.graphics.*;
import android.util.SparseArray;

// All boards share the same decoded parts. Shadows are made from each silhouette
// once, then moved independently as the part sinks into or lifts off the wood.
final class Pieces {
  private final Resources res;
  private final SparseArray<Bitmap> images = new SparseArray<>();
  private final SparseArray<Bitmap> shadows = new SparseArray<>();
  private final RectF dst = new RectF();
  private final Paint paint = new Paint(Paint.ANTI_ALIAS_FLAG | Paint.FILTER_BITMAP_FLAG);
  private final Paint glow = new Paint(Paint.ANTI_ALIAS_FLAG);
  private final ColorFilter[] shades = new ColorFilter[65];
  private final SparseArray<Bitmap> outlines = new SparseArray<>();
  private final SparseArray<Shader> rounded = new SparseArray<>();
  private final Paint side = new Paint(Paint.ANTI_ALIAS_FLAG | Paint.FILTER_BITMAP_FLAG);
  private final Matrix place = new Matrix();
  private Thread loader;
  Canvas canvas;
  // Pixels per board unit.
  float scale = 1;

  Pieces(Resources res) {
    this.res = res;
    glow.setXfermode(new PorterDuffXfermode(PorterDuff.Mode.ADD));
  }

  // The pictures of one part at each angle of a swinging door.
  int[] views(String part) {
    String owner = res.getResourcePackageName(R.drawable.leaf);
    int[] ids = new int[Hinged.VIEWS];
    for (int i = 0; i < ids.length; i++) {
      String name = part + (i < 10 ? "_0" : "_") + i;
      ids[i] = res.getIdentifier(name, "drawable", owner);
    }
    return ids;
  }

  Bitmap image(int id) {
    synchronized (images) {
      Bitmap b = images.get(id);
      if (b != null) return b;
    }
    // A finger may skip ahead of the loader. Never wait on another frame's decode.
    BitmapFactory.Options options = new BitmapFactory.Options();
    if (Runtime.getRuntime().maxMemory() < 192L * 1024 * 1024) options.inSampleSize = 2;
    Bitmap b = BitmapFactory.decodeResource(res, id, options);
    // Doors standing open and the small buttons shrink their art far below its own size.
    b.setHasMipMap(true);
    synchronized (images) {
      images.put(id, b);
    }
    return b;
  }

  // Decode everything once the first toy is on screen, so changing toys never waits.
  void prepare(int[][] raised, int[]... flat) {
    if (loader != null) return;
    loader =
        new Thread(
            () -> {
              android.os.Process.setThreadPriority(android.os.Process.THREAD_PRIORITY_BACKGROUND);
              for (int[] ids : raised) {
                for (int id : ids) {
                  if (Thread.currentThread().isInterrupted()) return;
                  silhouette(id).prepareToDraw();
                  image(id).prepareToDraw();
                }
              }
              for (int[] ids : flat) {
                for (int id : ids) {
                  if (Thread.currentThread().isInterrupted()) return;
                  image(id).prepareToDraw();
                }
              }
            },
            "Toy artwork");
    loader.start();
  }

  void stopLoading() {
    if (loader != null) loader.interrupt();
  }

  // Dims whatever is drawn next, down to black at zero.
  void light(float level) {
    int step = Math.round(64 * Mechanisms.clamp(level));
    if (step == 64) {
      paint.setColorFilter(null);
      return;
    }
    if (shades[step] == null) {
      int v = 255 * step / 64;
      shades[step] = new LightingColorFilter(Color.rgb(v, v, v), 0);
    }
    paint.setColorFilter(shades[step]);
  }

  // A sharp one-colour outline, lit from above. Small hardware is rounded, so it shades from top
  // to bottom, while the edge of a door stays even.
  void edge(int id, float x, float y, float w, float h, int color, boolean round) {
    Bitmap outline = outlines.get(id);
    if (outline == null) outlines.put(id, outline = image(id).extractAlpha());
    side.setShader(null);
    side.setColor(color);
    if (round) {
      Shader shade = rounded.get(color);
      if (shade == null) {
        int[] tones = {tone(color, 1.5f), tone(color, 1.15f), tone(color, .55f)};
        shade = new LinearGradient(0, 0, 0, 1, tones, null, Shader.TileMode.CLAMP);
        rounded.put(color, shade);
      }
      place.setScale(1, h);
      place.postTranslate(0, y);
      shade.setLocalMatrix(place);
      side.setShader(shade);
    }
    dst.set(x, y, x + w, y + h);
    canvas.drawBitmap(outline, null, dst, side);
  }

  private static int tone(int color, float level) {
    return Color.rgb(
        Math.min(255, Math.round(Color.red(color) * level)),
        Math.min(255, Math.round(Color.green(color) * level)),
        Math.min(255, Math.round(Color.blue(color) * level)));
  }

  void glow(Shader shader, float x, float y, float radius, float opacity) {
    if (opacity <= .004f) return;
    canvas.save();
    canvas.translate(x, y);
    canvas.scale(radius, radius);
    glow.setShader(shader);
    glow.setAlpha(Math.round(255 * Math.min(1, opacity)));
    canvas.drawCircle(0, 0, 1, glow);
    canvas.restore();
  }

  // The animals rest their paws on this base line.
  void friend(int index, float x, float base, float size) {
    draw(Painter.FRIENDS[index], x - size / 2, base - size * .967f, size, size);
  }

  void draw(int id, float x, float y, float w, float h) {
    draw(id, x, y, w, h, 255);
  }

  void draw(int id, float x, float y, float w, float h, int alpha) {
    dst.set(x, y, x + w, y + h);
    paint.setAlpha(alpha);
    canvas.drawBitmap(image(id), null, dst, paint);
  }

  void raised(int id, float x, float y, float w, float h, float lift) {
    shadow(id, x, y, w, h, lift);
    draw(id, x, y, w, h);
  }

  private Bitmap silhouette(int id) {
    synchronized (shadows) {
      Bitmap shadow = shadows.get(id);
      if (shadow != null) return shadow;
    }
    Bitmap b = image(id);
    Paint blur = new Paint();
    float radius = Math.max(2, Math.min(18, Math.min(b.getWidth(), b.getHeight()) * .06f));
    blur.setMaskFilter(new BlurMaskFilter(radius, BlurMaskFilter.Blur.NORMAL));
    Bitmap shadow = b.extractAlpha(blur, null);
    synchronized (shadows) {
      shadows.put(id, shadow);
    }
    return shadow;
  }

  void shadow(int id, float x, float y, float w, float h, float lift) {
    Bitmap b = image(id), shadow = silhouette(id);
    float extraW = (shadow.getWidth() - b.getWidth()) * .5f * w / b.getWidth();
    float extraH = (shadow.getHeight() - b.getHeight()) * .5f * h / b.getHeight();
    dst.set(x - extraW, y - extraH, x + w + extraW, y + h + extraH);
    dst.offset(lift * .36f, lift);
    paint.setColor(0x80190702);
    canvas.drawBitmap(shadow, null, dst, paint);
  }
}
