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
  private Thread hingeLoader, wheelLoader;
  Canvas canvas;

  Pieces(Resources res) {
    this.res = res;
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
    synchronized (images) {
      images.put(id, b);
    }
    return b;
  }

  void prepareHinge() {
    if (hingeLoader == null) hingeLoader = prepare("Door artwork", Painter.HINGE);
  }

  void prepareWheel() {
    if (wheelLoader == null) wheelLoader = prepare("Wheel artwork", SwitchboardArt.LAYERS);
  }

  private Thread prepare(String name, int[] parts) {
    Thread loader =
        new Thread(
            () -> {
              android.os.Process.setThreadPriority(android.os.Process.THREAD_PRIORITY_BACKGROUND);
              for (int id : parts) {
                if (Thread.currentThread().isInterrupted()) return;
                image(id).prepareToDraw();
              }
            },
            name);
    loader.start();
    return loader;
  }

  void stopLoading() {
    if (hingeLoader != null) hingeLoader.interrupt();
    if (wheelLoader != null) wheelLoader.interrupt();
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
    Bitmap b = image(id), shadow = shadows.get(id);
    if (shadow == null) {
      Paint blur = new Paint();
      float radius = Math.max(2, Math.min(18, Math.min(b.getWidth(), b.getHeight()) * .06f));
      blur.setMaskFilter(new BlurMaskFilter(radius, BlurMaskFilter.Blur.NORMAL));
      shadow = b.extractAlpha(blur, null);
      shadows.put(id, shadow);
    }
    float extraW = (shadow.getWidth() - b.getWidth()) * .5f * w / b.getWidth();
    float extraH = (shadow.getHeight() - b.getHeight()) * .5f * h / b.getHeight();
    dst.set(x - extraW, y - extraH, x + w + extraW, y + h + extraH);
    dst.offset(lift * .36f, lift);
    paint.setColor(0x80190702);
    canvas.drawBitmap(shadow, null, dst, paint);
    draw(id, x, y, w, h);
  }
}
