package com.alexgorbatchev.clickclack;

import android.app.AlertDialog;
import android.graphics.Bitmap;
import android.graphics.Canvas;
import android.graphics.drawable.Drawable;
import android.os.Build;
import android.os.Bundle;
import android.view.View;
import android.view.WindowInsets;
import java.io.FileOutputStream;
import java.io.IOException;

// Packaged only in the glossary app. Android owns the icon and the grown-ups' dialog.
public class Photos extends Game {
  private native void shoot(String directory, String scenes, int fps);

  private native void previewUpdate(String scene);

  private boolean requested;

  @Override
  public void onCreate(Bundle state) {
    getSharedPreferences("play", MODE_PRIVATE).edit().clear().commit();
    super.onCreate(state);
  }

  @Override
  public void onWindowFocusChanged(boolean focus) {
    super.onWindowFocusChanged(focus);
    if (!focus || requested || view == null) return;
    requested = true;
    String scenes = getIntent().getStringExtra("scenes");
    if (scenes == null) return;
    if (scenes.startsWith("panel")) {
      panel(scenes);
      return;
    }
    if (scenes.contains("icon")) icon();
    shoot(getFilesDir().toString(), scenes, getIntent().getIntExtra("fps", 20));
  }

  private void panel(String scene) {
    WindowInsets insets = view.getRootWindowInsets();
    if (insets == null
        || (Build.VERSION.SDK_INT >= 30 && insets.isVisible(WindowInsets.Type.systemBars())))
      view.postDelayed(() -> panel(scene), 100);
    else
      view.postDelayed(
          () -> {
            openPanel();
            if (!scene.equals("panel")) {
              whenShown(
                  dialog,
                  () -> {
                    showUpdateDialog();
                    whenShown(updates, () -> previewUpdate(scene));
                  });
            }
          },
          500);
  }

  // Match a real check. Changing the dialog before its first layout can move
  // Android's progress bar and title by a few pixels in consecutive captures.
  private void whenShown(AlertDialog owner, Runnable next) {
    View decor = owner.getWindow().getDecorView();
    if (decor.hasWindowFocus()) next.run();
    else decor.postOnAnimation(() -> whenShown(owner, next));
  }

  private void icon() {
    Bitmap picture = Bitmap.createBitmap(640, 640, Bitmap.Config.ARGB_8888);
    Drawable icon = getDrawable(R.drawable.icon);
    icon.setBounds(100, 100, 540, 540);
    icon.draw(new Canvas(picture));
    try (FileOutputStream out = openFileOutput("icon.png", MODE_PRIVATE)) {
      if (!picture.compress(Bitmap.CompressFormat.PNG, 100, out)) throw new IOException("No icon");
    } catch (IOException e) {
      throw new IllegalStateException(e);
    }
  }
}
