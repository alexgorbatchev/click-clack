package com.alexgorbatchev.clickclack;

import android.graphics.Bitmap;
import android.graphics.Canvas;
import android.graphics.drawable.Drawable;
import android.os.Build;
import android.os.Bundle;
import android.view.WindowInsets;
import java.io.FileOutputStream;
import java.io.IOException;

// Packaged only in the glossary app. Android owns the icon and the grown-ups' dialog.
public class Photos extends Game {
  private native void shoot(String directory, String scenes, int fps);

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
    if (scenes.equals("panel")) {
      panel();
      return;
    }
    if (scenes.contains("icon")) icon();
    shoot(getFilesDir().toString(), scenes, getIntent().getIntExtra("fps", 20));
  }

  private void panel() {
    WindowInsets insets = view.getRootWindowInsets();
    if (insets == null
        || (Build.VERSION.SDK_INT >= 30 && insets.isVisible(WindowInsets.Type.systemBars())))
      view.postDelayed(this::panel, 100);
    else view.postDelayed(this::openPanel, 500);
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
