package com.alexgorbatchev.clickclack;

import static java.lang.Math.*;

import android.graphics.Bitmap;
import android.graphics.Canvas;
import android.graphics.drawable.Drawable;
import android.os.Bundle;
import android.os.SystemClock;
import android.view.WindowInsets;
import java.io.File;
import java.io.FileOutputStream;
import java.io.IOException;
import java.io.PrintWriter;
import java.util.ArrayDeque;
import java.util.concurrent.ExecutorService;
import java.util.concurrent.Executors;
import java.util.concurrent.Future;

// Draws the glossary's scenes with the game's own boards. Each scene plays with a new board that is
// never on screen, so only the steps below move it and every run gives the same pictures.
// Coordinates are board units, measured from the corner of a toy.
public class Photos extends Game {
  private static final int WIDTH = 1080, HEIGHT = 2342, CLIP = 640;

  private interface Act {
    void at(float t);
  }

  private final ExecutorService writers = Executors.newFixedThreadPool(4);
  private Board board;
  private File out;
  private String scene;
  private PrintWriter list;
  private int fps;
  private long held = -1;

  @Override
  public void onCreate(Bundle state) {
    // Forget the toy that an earlier scene chose.
    getSharedPreferences("play", MODE_PRIVATE).edit().clear().commit();
    super.onCreate(state);
    out = getFilesDir();
    fps = getIntent().getIntExtra("fps", 20);
    String[] scenes = getIntent().getStringExtra("scenes").split(",");
    if (scenes[0].equals("panel")) return;
    new Thread(() -> shootAll(scenes)).start();
  }

  // The panel is a real dialog, photographed from the screen.
  @Override
  public void onWindowFocusChanged(boolean focus) {
    super.onWindowFocusChanged(focus);
    if (focus && dialog == null && getIntent().getStringExtra("scenes").equals("panel")) panel();
  }

  // The panel is lower while the system bars still slide away. In the game they are long gone.
  private void panel() {
    WindowInsets insets = view.getRootWindowInsets();
    if (insets == null || insets.isVisible(WindowInsets.Type.systemBars()))
      view.postDelayed(this::panel, 100);
    else if (dialog == null) view.postDelayed(this::open, 500);
  }

  private void open() {
    if (dialog == null) settings();
  }

  private void shootAll(String[] scenes) {
    String result = "PASS";
    try (PrintWriter lines = new PrintWriter(new File(out, "list"))) {
      list = lines;
      for (String name : scenes) {
        prefs.edit().clear().commit();
        scene = name;
        minutes = 0;
        held = -1;
        hold(WIDTH, HEIGHT);
        shoot();
      }
    } catch (Throwable e) {
      result = scene + ": " + android.util.Log.getStackTraceString(e);
    }
    try (PrintWriter done = new PrintWriter(new File(out, "result"))) {
      done.println(result);
    } catch (IOException e) {
      throw new RuntimeException(e);
    }
  }

  private void hold(int width, int height) {
    board = new Board();
    board.layout(0, 0, width, height);
  }

  private void shoot() throws Exception {
    switch (scene) {
      case "icon":
        icon();
        break;
      case "sideways":
        hold(HEIGHT, WIDTH);
        both(4, 6);
        still();
        break;
      case "unfolded":
        hold(2076, 2152);
        both(0, 3);
        still();
        break;
      case "gear":
        clip(2, 248, 752, 145, 145, t -> gear(t / 2.05f));
        break;
      case "moon":
        minutes = 5;
        deadline = 1;
        still();
        break;
      default:
        String toy = scene.substring(0, scene.indexOf('-'));
        if (toy.equals("door")) door();
        if (toy.equals("train")) train();
        if (toy.equals("marbles")) marbles();
        if (toy.equals("wheel")) wheel();
        if (toy.equals("lift")) lift();
        if (toy.equals("latches")) latches();
        if (toy.equals("rocket")) rocket();
        if (toy.equals("wall")) wall();
    }
  }

  private void door() throws Exception {
    Door d = board.door;
    switch (scene) {
      case "door-shut":
        still();
        break;
      case "door-open":
        d.bolt.set(0);
        d.key.set(0);
        d.swing.set(1);
        still();
        break;
      case "door-peek":
        clip(1.4f, 50, 20, 300, 300, t -> tap(d, t, .2f, 200, 180));
        break;
      case "door-bolt":
        clip(
            2.6f,
            40,
            186,
            370,
            370,
            t -> {
              drag(d, t, .3f, 1.1f, 195, 371, 85, 371);
              tap(d, t, 1.8f, 90, 371);
            });
        break;
      case "door-key":
        clip(
            2.6f,
            -5,
            420,
            240,
            240,
            t -> {
              drag(d, t, .3f, 1.1f, 80, 560, 175, 560);
              tap(d, t, 1.8f, 116, 545);
            });
        break;
      case "door-rattle":
        clip(1.4f, 40, 300, 370, 370, t -> tap(d, t, .3f, 250, 545));
        break;
      case "door-swing":
        d.bolt.set(0);
        d.key.set(0);
        clip(
            4.6f,
            -5,
            -10,
            410,
            696,
            t -> {
              drag(d, t, .3f, 1.6f, 260, 540, 20, 540);
              tap(d, t, 2.8f, 150, 300);
            });
        break;
      default:
        throw new IllegalArgumentException();
    }
  }

  private void train() throws Exception {
    choose(1);
    Railway r = board.rail;
    switch (scene) {
      case "train-stopped":
        still();
        break;
      case "train-coaches":
        r.travel = 330;
        r.running = true;
        r.speed = 126;
        step(r, .5f);
        still();
        break;
      case "train-pass":
        r.travel = 700;
        r.running = true;
        r.speed = 126;
        clip(5, 0, 30, 400, 400, t -> {});
        break;
      case "train-whistle":
        clip(1.6f, 100, 50, 300, 300, t -> tap(r, t, .3f, 210, 250));
        break;
      case "train-barrier":
        clip(
            3.4f,
            0,
            76,
            400,
            600,
            t -> {
              drag(r, t, .3f, 1.3f, 95, 604, 95, 478);
              drag(r, t, 2, 2.8f, 95, 480, 95, 606);
            });
        break;
      case "train-bell":
        clip(1.6f, 139, 410, 261, 261, t -> tap(r, t, .3f, 269, 536));
        break;
      default:
        throw new IllegalArgumentException();
    }
  }

  private void marbles() throws Exception {
    choose(2);
    Marbles m = board.marbles;
    if (scene.equals("marbles-waiting")) {
      for (int i = 0; i < 3; i++) drop(m);
      still();
      return;
    }
    switch (scene) {
      case "marbles-dispenser":
        clip(2, 20, 15, 310, 310, t -> tap(m, t, .3f, 212, 74));
        break;
      case "marbles-trip":
        drop(m);
        clip(5.6f, 0, 0, 400, 676, t -> tap(m, t, .3f, 291, 160));
        break;
      case "marbles-pinwheel":
        clip(1.8f, 58, 147, 280, 280, t -> tap(m, t, .3f, 220, 300));
        break;
      case "marbles-bells":
        clip(2.6f, 52, 330, 300, 300, t -> drag(m, t, .3f, .9f, 126, 446, 278, 482));
        break;
      case "marbles-catch":
        m.gate.set(1);
        m.down(212, 74);
        m.up(false);
        while (m.balls.get(0).segment < 4 || m.balls.get(0).distance < 170) step(m, .05f);
        clip(1.8f, 160, 430, 240, 240, t -> {});
        break;
      default:
        throw new IllegalArgumentException();
    }
  }

  private void drop(Marbles m) {
    m.down(212, 74);
    m.up(false);
    step(m, 2);
  }

  private void wheel() throws Exception {
    choose(3);
    Switchboard w = board.switches;
    if (scene.equals("wheel-bulbs")) {
      clip(1.6f, -5, 0, 410, 676, t -> tap(w, t, .3f, 260, 533));
      return;
    }
    for (int i = 0; i < 3; i++) {
      if (scene.equals("wheel-lit") && i == 1) continue;
      w.down(260, 455 + 78 * i);
      w.up(false);
    }
    step(w, 1);
    switch (scene) {
      case "wheel-lit":
        still();
        break;
      case "wheel-crank":
        clip(3, 0, 420, 240, 240, t -> circle(w, t, .3f, 2.3f, 104, 533, 54, 0, 540));
        break;
      case "wheel-border":
        clip(
            3,
            0,
            0,
            400,
            400,
            t -> {
              tap(w, t, .3f, 104, 533);
              tap(w, t, .6f, 104, 533);
            });
        break;
      case "wheel-party":
        clip(3, 0, 0, 400, 400, t -> tap(w, t, .1f + .3f * min(3, (int) (t / .3f)), 104, 533));
        break;
      case "wheel-hop":
        clip(1.6f, 80, 20, 240, 240, t -> tap(w, t, .3f, 200, 122));
        break;
      default:
        throw new IllegalArgumentException();
    }
  }

  private void lift() throws Exception {
    choose(4);
    Lift l = board.lift;
    switch (scene) {
      case "lift-called":
        for (int y = 152; y <= 432; y += 280) {
          l.down(340, y);
          l.up(false);
        }
        still();
        break;
      case "lift-ride":
        clip(4.6f, 0, 0, 400, 676, t -> tap(l, t, .3f, 340, 152));
        break;
      case "lift-swap":
        l.down(340, 152);
        l.up(false);
        while (l.walk == 0) step(l, .05f);
        clip(1.4f, 0, 20, 290, 290, t -> {});
        break;
      default:
        throw new IllegalArgumentException();
    }
  }

  private void latches() throws Exception {
    choose(5);
    Latches k = board.latches;
    switch (scene) {
      case "latches-shut":
        still();
        break;
      case "latches-open":
        open(k, 0);
        step(k, 3);
        still();
        break;
      case "latches-hook":
        clip(2, -5, 15, 320, 320, t -> drag(k, t, .3f, 1.1f, 180, 216, 120, 110));
        break;
      case "latches-dial":
        clip(2.6f, 85, 15, 320, 320, t -> circle(k, t, .3f, 1.7f, 289, 228, 50, 90, 185));
        break;
      case "latches-buttons":
        clip(
            2.8f,
            -5,
            347,
            320,
            320,
            t -> {
              tap(k, t, .3f, 66, 532);
              tap(k, t, .8f, 128, 532);
              tap(k, t, 1.3f, 97, 586);
            });
        break;
      case "latches-slot":
        clip(2.8f, 85, 347, 320, 320, t -> slot(k, t));
        break;
      case "latches-close":
        open(k, 0);
        step(k, 3);
        clip(2, -5, 15, 320, 320, t -> tap(k, t, .3f, 97, 200));
        break;
      case "latches-stars":
        for (int i = 0; i < 3; i++) open(k, i);
        k.latch[3].set(0);
        step(k, 3);
        clip(2.8f, 0, 0, 400, 676, t -> tap(k, t, .2f, 289, 552));
        break;
      default:
        throw new IllegalArgumentException();
    }
  }

  private void open(Latches k, int door) {
    k.latch[door].set(0);
    k.swing[door].set(1);
  }

  private void slot(Latches k, float t) {
    if (now(t, .3f)) k.down(252, 598);
    float along = 228 * max(0, min(1, (t - .3f) / 1.5f));
    if (t > .3f && t < 1.9f)
      k.move(252 + max(0, min(74, along - 76)), max(522, max(598 - along, 370 + along)));
    if (now(t, 1.9f)) k.up(false);
  }

  private void rocket() throws Exception {
    choose(6);
    Rocket r = board.rocket;
    switch (scene) {
      case "rocket-pad":
        still();
        break;
      case "rocket-lit":
        r.down(158, 484);
        r.up(false);
        r.cover.set(1);
        still();
        break;
      case "rocket-space":
        fly(r, 6);
        still();
        break;
      case "rocket-legs":
        clip(
            2.6f,
            0,
            130,
            400,
            546,
            t -> {
              tap(r, t, .3f, 218, 484);
              tap(r, t, 1.5f, 218, 484);
            });
        break;
      case "rocket-throttle":
        clip(3, 0, 0, 400, 676, t -> drag(r, t, .3f, 1.2f, 76, 612, 76, 510));
        break;
      case "rocket-guard":
        clip(
            2.6f,
            220,
            480,
            180,
            180,
            t -> {
              tap(r, t, .3f, 320, 590);
              tap(r, t, 1.5f, 320, 538);
            });
        break;
      case "rocket-launch":
        r.cover.set(1);
        clip(1.8f, 0, 0, 400, 676, t -> tap(r, t, .3f, 320, 590));
        break;
      case "rocket-loop":
        r.cover.set(1);
        r.down(320, 590);
        r.up(false);
        while (r.height <= Rocket.CRUISE) step(r, .05f);
        clip(2.6f, 0, 0, 400, 412, t -> {});
        break;
      case "rocket-steer":
        fly(r, 4);
        clip(
            3,
            0,
            0,
            400,
            412,
            t -> {
              drag(r, t, .3f, 1.1f, 200, 300, 290, 300);
              drag(r, t, 1.4f, 2.4f, 290, 300, 110, 300);
            });
        break;
      case "rocket-landing":
        fly(r, 4);
        r.lever.target = 0;
        while (r.height > .2f) step(r, .05f);
        clip(3.4f, 0, 0, 400, 412, t -> {});
        break;
      case "rocket-horn":
        clip(1.8f, 0, 0, 400, 540, t -> tap(r, t, .3f, 278, 484));
        break;
      case "rocket-arm":
        fly(r, 4);
        clip(3.2f, 0, 0, 400, 540, t -> tap(r, t, .3f, 338, 484));
        break;
      case "rocket-fireworks":
        clip(2.6f, 0, 0, 400, 676, t -> tap(r, t, .3f, 163, 586));
        break;
      case "rocket-balls":
        fly(r, 4);
        clip(
            4,
            0,
            0,
            400,
            676,
            t -> {
              tap(r, t, .3f, 225, 586);
              tap(r, t, .9f, 225, 586);
            });
        break;
      case "rocket-saucer":
        clip(2, 200, 60, 200, 200, t -> tap(r, t, .3f, r.space.saucers[1].x, 196));
        break;
      case "rocket-planet":
        fly(r, 4);
        while (r.space.worldY(1) < 130 || r.space.worldY(1) > 160) step(r, .05f);
        r.space.saucers[1].awayX = -240;
        clip(2, 190, 40, 210, 210, t -> tap(r, t, .3f, 330, r.space.worldY(1) + 24));
        break;
      case "rocket-twinkle":
        fly(r, 4);
        clip(2, 0, 0, 400, 412, t -> drag(r, t, .3f, 1.5f, 60, 330, 330, 330));
        break;
      default:
        throw new IllegalArgumentException();
    }
  }

  private void wall() throws Exception {
    choose(7);
    Wall w = board.wall;
    switch (scene) {
      case "wall-rest":
        still();
        break;
      case "wall-cannon":
        clip(2.4f, 0, 0, 400, 676, t -> tap(w, t, .3f, 43, 600));
        break;
      case "wall-bumpers":
        clip(
            2,
            100,
            20,
            280,
            200,
            t -> {
              tap(w, t, .1f, 160, 50);
              tap(w, t, .5f, 318, 130);
              tap(w, t, .9f, 235, 92);
            });
        break;
      case "wall-seesaw":
        clip(2.4f, 90, 120, 260, 200, t -> tap(w, t, .3f, 285, 170));
        break;
      case "wall-toaster":
        clip(2, 70, 220, 160, 160, t -> tap(w, t, .3f, 126, 330));
        break;
      case "wall-box":
        clip(2.2f, 230, 205, 170, 190, t -> tap(w, t, .3f, 340, 340));
        break;
      case "wall-dominoes":
        clip(4.4f, 74, 380, 240, 120, t -> tap(w, t, .3f, 104, 440));
        break;
      case "wall-fan":
        clip(
            3,
            74,
            380,
            326,
            220,
            t -> {
              tap(w, t, .2f, 352, 440);
              tap(w, t, .5f, 285, 398);
              tap(w, t, 1.1f, 285, 398);
            });
        break;
      case "wall-trapdoor":
        for (int i = 0; i < 3; i++) {
          w.down(225 + 25 * i, 505);
          w.up(false);
          step(w, .3f);
        }
        clip(2, 80, 490, 230, 170, t -> tap(w, t, .3f, 246, 552));
        break;
      case "wall-window":
        clip(1.6f, 76, 492, 104, 104, t -> tap(w, t, .3f, 128, 545));
        break;
      case "wall-star":
        clip(5, 0, 0, 400, 676, t -> tap(w, t, .2f, 340, 606));
        break;
      case "wall-drop":
        clip(2.4f, 70, 20, 320, 400, t -> drag(w, t, .2f, 1.2f, 110, 180, 350, 240));
        break;
      default:
        throw new IllegalArgumentException();
    }
  }

  private void fly(Rocket r, float seconds) {
    r.lever.set(1);
    r.legs.target = 0;
    step(r, seconds);
  }

  private void icon() throws Exception {
    Bitmap picture = Bitmap.createBitmap(CLIP, CLIP, Bitmap.Config.ARGB_8888);
    Drawable icon = getDrawable(R.drawable.icon);
    icon.setBounds(100, 100, 540, 540);
    icon.draw(new Canvas(picture));
    save(picture, 2);
  }

  private void choose(int toy) {
    board.select(board.focus, toy);
  }

  private void both(int left, int right) {
    board.panes[0].toy = left;
    board.panes[1].toy = right;
  }

  // Fill the ring without the clock, which would open the panel at the end.
  private void gear(float progress) {
    held = round(1800 * progress);
  }

  private void step(Mechanisms toy, float seconds) {
    for (int i = round(seconds * 60); i > 0; i--) toy.step(1f / 60);
  }

  private boolean now(float t, float moment) {
    return round(t * fps) == round(moment * fps);
  }

  private void tap(Mechanisms toy, float t, float moment, float x, float y) {
    if (now(t, moment)) toy.down(x, y);
    if (now(t, moment + .1f)) toy.up(false);
  }

  private void drag(
      Mechanisms toy, float t, float from, float to, float x, float y, float u, float v) {
    if (now(t, from)) toy.down(x, y);
    float s = max(0, min(1, (t - from) / (to - from)));
    s = s * s * (3 - 2 * s);
    if (t > from && round(t * fps) <= round(to * fps)) toy.move(x + (u - x) * s, y + (v - y) * s);
    if (now(t, to)) toy.up(false);
  }

  // Turn a finger round a centre, from one angle through another, in degrees clockwise from right.
  private void circle(
      Mechanisms toy,
      float t,
      float from,
      float to,
      float x,
      float y,
      float radius,
      float start,
      float turn) {
    double angle = toRadians(start + turn * max(0, min(1, (t - from) / (to - from))));
    float u = x + radius * (float) cos(angle), v = y + radius * (float) sin(angle);
    if (now(t, from)) toy.down(u, v);
    if (t > from && round(t * fps) <= round(to * fps)) toy.move(u, v);
    if (now(t, to)) toy.up(false);
  }

  private void still() throws Exception {
    Bitmap picture =
        Bitmap.createBitmap(board.getWidth(), board.getHeight(), Bitmap.Config.ARGB_8888);
    draw(new Canvas(picture));
    save(picture, board.scale);
  }

  // Film one box of the toy. Each frame shows the state before the toy moves on.
  private void clip(float seconds, float x, float y, float w, float h, Act act) throws Exception {
    float size = CLIP / max(w, h);
    int width = round(w * size / 2) * 2, height = round(h * size / 2) * 2;
    File frames = new File(out, "frames/" + scene);
    if (!frames.mkdirs()) throw new IOException("Cannot make " + frames);
    Mechanisms toy = board.toys[board.panes[board.focus].toy];
    // Writing takes longer than drawing, so frames are written side by side.
    ArrayDeque<Future<?>> writing = new ArrayDeque<>();
    for (int i = 0; i < round(seconds * fps); i++) {
      act.at(i / (float) fps);
      Bitmap picture = Bitmap.createBitmap(width, height, Bitmap.Config.ARGB_8888);
      Canvas canvas = new Canvas(picture);
      canvas.scale(size / board.scale, size / board.scale);
      canvas.translate(-board.origin(board.focus) - x * board.scale, -board.top - y * board.scale);
      draw(canvas);
      if (i == 0) save(picture, size);
      File file = new File(frames, String.format("%04d.png", i));
      writing.add(
          writers.submit(
              () -> {
                write(picture, file);
                picture.recycle();
                return null;
              }));
      if (writing.size() > 8) writing.remove().get();
      toy.step(1f / fps);
    }
    for (Future<?> frame : writing) frame.get();
  }

  private void draw(Canvas canvas) {
    long now;
    do {
      now = SystemClock.uptimeMillis();
      board.last = 0;
      if (held >= 0) board.hold = now - held;
      board.onDraw(canvas);
      // The ring follows the clock, so draw it again when time passed before the board read it.
    } while (held >= 0 && board.last != now);
  }

  private void save(Bitmap picture, float scale) throws Exception {
    write(picture, new File(out, scene + ".png"));
    list.println(
        scene + " " + scale + " " + picture.getWidth() / scale + " " + picture.getHeight() / scale);
  }

  private static void write(Bitmap picture, File file) throws IOException {
    try (FileOutputStream data = new FileOutputStream(file)) {
      if (!picture.compress(Bitmap.CompressFormat.PNG, 100, data)) throw new IOException("No PNG");
    }
  }
}
