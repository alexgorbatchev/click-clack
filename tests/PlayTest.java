package com.alexgorbatchev.clickclack;

import static android.content.pm.ActivityInfo.*;
import static android.view.MotionEvent.*;

import android.app.AlertDialog;
import android.graphics.Bitmap;
import android.graphics.Rect;
import android.os.*;
import android.view.*;
import android.widget.CheckBox;
import android.widget.RadioButton;
import java.io.*;
import java.net.InetAddress;
import java.net.ServerSocket;
import java.net.Socket;
import java.nio.charset.StandardCharsets;
import java.util.*;
import java.util.concurrent.*;
import java.util.function.BooleanSupplier;
import org.jacoco.agent.rt.RT;

/** Exercises the JNI host, GPUI presentation and Android controls in a separate installation. */
public class PlayTest extends Game {
  static {
    System.setProperty("jacoco-agent.output", "none");
  }

  // A second launch must get a working window in the existing GPUI process.
  static boolean exited;
  boolean begun;
  boolean fallback;
  boolean focusReturned;
  volatile boolean destroyed, drawn;
  final Set<String> cues = ConcurrentHashMap.newKeySet();

  @Override
  public void onCreate(Bundle state) {
    fallback = getIntent().getBooleanExtra("fallback", false);
    if (fallback && !getIntent().getBooleanExtra("reopen", false))
      getSharedPreferences("play", MODE_PRIVATE).edit().putBoolean("starting", true).commit();
    super.onCreate(state);
    setRequestedOrientation(SCREEN_ORIENTATION_PORTRAIT);
  }

  @Override
  public void onWindowFocusChanged(boolean focus) {
    super.onWindowFocusChanged(focus);
    focusReturned = focus;
    if (focus && !begun) {
      begun = true;
      new Thread(this::run, "playthrough").start();
    }
  }

  @Override
  void firstFrame() {
    super.firstFrame();
    drawn = true;
  }

  @Override
  void feedback(String name, boolean haptic) {
    cues.add(name);
    super.feedback(name, haptic);
  }

  @Override
  protected void onDestroy() {
    super.onDestroy();
    destroyed = true;
  }

  void run() {
    String result = "PASS";
    try {
      if (getIntent().getBooleanExtra("reopen", false)) {
        check(exited, "Android restarted the test process");
        firstDraw();
        check(minutes == 5 && !resting(), "saved timer");
        check(outlines, "saved object outlines");
        check(prefs.getInt("board", -1) == 6, "restored board");
        Thread.sleep(220);
        int before = picture();
        ui(() -> tap(752, 1970));
        await("wheel after reopening", () -> prefs.getInt("board", -1) == 3);
        Thread.sleep(220);
        check(before != picture(), "same screen after reopening and changing boards");
        check(cues.contains("click"), "missing feedback after reopening");
        ui(this::openPanel);
        try (ServerSocket server = localFeed()) {
          currentVersion(server, this::checkForUpdates);
        }
      } else {
        exercise();
        exited = true;
      }
    } catch (Throwable e) {
      StringWriter trace = new StringWriter();
      e.printStackTrace(new PrintWriter(trace));
      result = trace.toString();
    }
    try (FileOutputStream data = openFileOutput("coverage.exec", 0)) {
      data.write(RT.getAgent().getExecutionData(false));
    } catch (Throwable e) {
      result += e.toString();
    }
    try (PrintWriter out = new PrintWriter(openFileOutput("result", 0))) {
      out.println(result);
    } catch (IOException ex) {
      throw new RuntimeException(ex);
    }
  }

  void ui(Runnable action) throws Exception {
    FutureTask<Void> task = new FutureTask<>(action, null);
    runOnUiThread(task);
    task.get(4, TimeUnit.SECONDS);
  }

  void await(String reason, BooleanSupplier condition) throws Exception {
    long end = SystemClock.uptimeMillis() + 7000;
    do {
      FutureTask<Boolean> task = new FutureTask<>(condition::getAsBoolean);
      runOnUiThread(task);
      if (task.get(4, TimeUnit.SECONDS)) return;
      Thread.sleep(30);
    } while (SystemClock.uptimeMillis() < end);
    throw new AssertionError(reason);
  }

  // Read Android's presented surface. An empty GPUI scene can skip a valid offscreen draw.
  int picture() throws Exception {
    Bitmap bitmap = Bitmap.createBitmap(72, 128, Bitmap.Config.ARGB_8888);
    // The initial GPU submission can precede the first buffer on the SurfaceView.
    long end = SystemClock.uptimeMillis() + 4000;
    int result;
    do {
      CompletableFuture<Integer> status = new CompletableFuture<>();
      ui(() -> PixelCopy.request(view, bitmap, status::complete, new Handler(getMainLooper())));
      result = status.get(4, TimeUnit.SECONDS);
      if (result != PixelCopy.ERROR_SOURCE_NO_DATA) break;
      Thread.sleep(30);
    } while (SystemClock.uptimeMillis() < end);
    check(result == PixelCopy.SUCCESS, "PixelCopy status " + result);
    int[] pixels = new int[72 * 128];
    bitmap.getPixels(pixels, 0, 72, 0, 0, 72, 128);
    bitmap.recycle();
    check(Arrays.stream(pixels).filter(p -> ((p >> 16) & 255) > 100).count() > 900, "empty screen");
    return Arrays.hashCode(pixels);
  }

  // Coordinates are in the fixture's 1080 x 2342 display pixels.
  void play(int index) {
    tap(119 + 211 * (index % 5), index < 5 ? 1970 : 2214);
    switch (index) {
      case 0:
        tap(530, 1000);
        tap(310, 1470);
        tap(720, 1413);
        break;
      case 1:
        tap(219, 482);
        tap(727, 1500);
        break;
      case 2:
        tap(173, 569);
        break;
      case 3:
        drag(547, 262, 922, 611);
        break;
      case 4:
        tap(900, 463);
        break;
      case 5:
        tap(306, 257);
        break;
      case 6:
        drag(215, 1662, 215, 1260);
        break;
      case 7:
        tap(921, 1665);
        break;
      case 8:
        tap(221, 1675);
        break;
      default:
        throw new AssertionError();
    }
  }

  void firstDraw() throws Exception {
    await(
        "first draw",
        () ->
            view != null
                && view.getWidth() == 1080
                && view.getHeight() == 2342
                && hasWindowFocus()
                && drawn
                && !prefs.contains("starting"));
    if (fallback) check(prefs.getBoolean("gl", false), "driver fallback");
  }

  // Layout changes before the replacement surface presents. A focus change
  // during rotation cancels touches, including a hold on the settings gear.
  void rotate(int orientation, int width, int height) throws Exception {
    ui(
        () -> {
          drawn = false;
          focusReturned = false;
          setRequestedOrientation(orientation);
        });
    await(
        "first frame after rotation",
        () -> view.getWidth() == width && view.getHeight() == height && drawn && hasWindowFocus());
    picture();
    // Android may transfer focus to the rotation animation after the first
    // frame. With transitions disabled the window can keep focus throughout.
    long end =
        SystemClock.uptimeMillis()
            + getResources().getInteger(android.R.integer.config_longAnimTime);
    await(
        "rotation focus",
        () -> hasWindowFocus() && (focusReturned || SystemClock.uptimeMillis() >= end));
  }

  // Only the test application points at this device-local feed.
  ServerSocket localFeed() throws IOException {
    ServerSocket server = new ServerSocket(38542, 1, InetAddress.getByName("127.0.0.1"));
    server.setSoTimeout(5000);
    return server;
  }

  void answer(ServerSocket server, Runnable tap, String body) throws Exception {
    ui(tap);
    try (Socket request = server.accept()) {
      request.setSoTimeout(3000);
      BufferedReader in =
          new BufferedReader(
              new InputStreamReader(request.getInputStream(), StandardCharsets.US_ASCII));
      check(in.readLine().startsWith("GET /update.json "), "unexpected request");
      while (!in.readLine().isEmpty()) {}
      byte[] bytes = body.getBytes(StandardCharsets.UTF_8);
      OutputStream out = request.getOutputStream();
      String header =
          "HTTP/1.1 200 OK\r\n"
              + "Connection: close\r\n"
              + "Content-Type: application/json\r\n"
              + "Content-Length: "
              + bytes.length
              + "\r\n\r\n";
      out.write(header.getBytes(StandardCharsets.US_ASCII));
      out.write(bytes);
    }
  }

  View setting(String label) {
    ArrayList<View> matches = new ArrayList<>();
    dialog.getWindow().getDecorView().findViewsWithText(matches, label, View.FIND_VIEWS_WITH_TEXT);
    check(matches.size() == 1, label);
    return matches.get(0);
  }

  void checkForUpdates() {
    check(setting("Check for updates").performClick(), "check for updates button");
  }

  void exerciseOutlines() throws Exception {
    int plain = picture();
    for (int action : new int[] {AlertDialog.BUTTON_NEGATIVE, AlertDialog.BUTTON_POSITIVE}) {
      ui(this::openPanel);
      await("outline settings", () -> dialog != null && dialog.isShowing());
      ui(
          () -> {
            CheckBox edges = (CheckBox) setting("Object outlines");
            check(!edges.isChecked(), "outlines default or cancel");
            edges.performClick();
            dialog.getButton(action).performClick();
          });
      await("return to door", () -> hasWindowFocus() && !dialog.isShowing());
      boolean saved = action == AlertDialog.BUTTON_POSITIVE;
      check(outlines == saved && prefs.getBoolean("outlines", false) == saved, "save outlines");
      Thread.sleep(220);
      check((picture() != plain) == saved, "door outline presentation");
    }
  }

  void updateAction() {
    updates.getButton(AlertDialog.BUTTON_POSITIVE).performClick();
  }

  void closeUpdate() throws Exception {
    ui(() -> updates.getButton(AlertDialog.BUTTON_NEGATIVE).performClick());
    await("return to parent panel", () -> !updates.isShowing() && dialog.isShowing());
  }

  void currentVersion(ServerSocket server, Runnable tap) throws Exception {
    answer(server, tap, "{\"schema\":1,\"versionCode\":1}");
    await(
        "current version",
        () ->
            updates.message.getText().toString().contains("You're running the latest version")
                && !updates.getButton(AlertDialog.BUTTON_POSITIVE).isShown());
    closeUpdate();
  }

  // Android stacks the three footer buttons on narrow displays.
  void narrowPanel() throws Exception {
    Window window = dialog.getWindow();
    ui(() -> window.setLayout(800, 1500));
    await(
        "stacked actions",
        () -> {
          if (window.getDecorView().getWidth() != 800) return false;
          View exit = dialog.getButton(AlertDialog.BUTTON_NEUTRAL);
          Rect visible = new Rect();
          return exit.getGlobalVisibleRect(visible) && visible.height() == exit.getHeight();
        });
    ui(
        () ->
            window.setLayout(
                WindowManager.LayoutParams.WRAP_CONTENT, WindowManager.LayoutParams.WRAP_CONTENT));
  }

  void exerciseUpdates() throws Exception {
    long before = deadline;
    try (ServerSocket server = localFeed()) {
      answer(server, this::checkForUpdates, "{}");
      await(
          "unusable response",
          () ->
              updates
                  .getButton(AlertDialog.BUTTON_POSITIVE)
                  .getText()
                  .toString()
                  .equals("Try again"));
      currentVersion(server, this::updateAction);
      String notes =
          String.join("\\n", Collections.nCopies(50, "• This is a long list of changes."));
      String release =
          "{\"schema\":1,\"versionCode\":10000,\"versionName\":\"test\",\"notes\":\"First\\n"
              + notes
              + "\\n"
              + "Last\",\"apks\":{\"universal\":{\"url\":\"https://example.invalid/test.apk\",\"size\":31000000,\"sha256\":\""
              + String.join("", Collections.nCopies(64, "0"))
              + "\"}}}";
      answer(server, this::checkForUpdates, release);
      await(
          "scrollable release notes",
          () ->
              updates.message.getText().toString().endsWith("Last")
                  && updates.scroll.canScrollVertically(1));
      ui(
          () -> {
            check(
                updates.message.getText().toString().contains("31.0\u00a0MB download\n\nFirst\n• "),
                "missing size or list");
            updateAction();
          });
      await(
          "install permission",
          () ->
              updates
                      .getButton(AlertDialog.BUTTON_POSITIVE)
                      .getText()
                      .toString()
                      .equals("Open settings")
                  && updates.scroll.getScrollY() == 0);
      closeUpdate();
      ui(
          () ->
              check(
                  ((RadioButton) dialog.findViewById(105)).isChecked() && before == deadline,
                  "update lost pending settings or changed the timer"));
    }
  }

  void exercise() throws Exception {
    firstDraw();
    check(sounds.containsKey("click") && sounds.containsKey("bell"), "audio samples");
    ui(
        () -> {
          onBackPressed();
          check(!isFinishing(), "back stays in game");
          if (Build.VERSION.SDK_INT >= 29)
            check(
                view.getSystemGestureExclusionRects().contains(new Rect(0, 0, 1080, 2342)),
                "edge drags");
        });
    exerciseOutlines();
    Set<Integer> screens = new HashSet<>();
    for (int i = 0; i < 9; i++) {
      int index = i;
      ui(() -> play(index));
      await("board " + i, () -> prefs.getInt("board", 0) == index);
      Thread.sleep(220);
      screens.add(picture());
    }
    check(screens.size() == 9, "distinct toy screens");
    cues.remove("ratchet");
    ui(() -> tap(860, 1675));
    await("rebuild the block tower", () -> cues.contains("ratchet"));
    cues.remove("boom");
    ui(() -> tap(221, 1675));
    await("wrecking ball impact", () -> cues.contains("boom"));
    check(cues.contains("click") && cues.contains("bell"), "native feedback " + cues);
    check(sounds.keySet().containsAll(cues), "missing samples for " + cues);
    rotate(SCREEN_ORIENTATION_LANDSCAPE, 2342, 1080);
    ui(
        () -> {
          tap(430, 540);
          tap(2100, 326);
          event(ACTION_DOWN, 620, 915);
          touch(
              ACTION_POINTER_DOWN | (1 << ACTION_POINTER_INDEX_SHIFT),
              new int[] {3, 9},
              620,
              915,
              1300,
              955);
          touch(ACTION_MOVE, new int[] {3, 9}, 638, 948, 1300, 740);
          touch(
              ACTION_POINTER_UP | (1 << ACTION_POINTER_INDEX_SHIFT),
              new int[] {3, 9},
              638,
              948,
              1300,
              740);
          event(ACTION_UP, 638, 948);
        });
    await(
        "two hands",
        () ->
            prefs.getInt("board", -1) == 6
                && prefs.getInt("other", -1) == 7
                && prefs.getInt("focus", -1) == 1);
    rotate(SCREEN_ORIENTATION_PORTRAIT, 1080, 2342);
    ui(
        () -> {
          tap(962, 2214);
          drag(962, 2214, 602, 2214);
          event(ACTION_DOWN, 962, 2214);
          event(ACTION_CANCEL, 962, 2214);
        });
    Thread.sleep(160);
    ui(
        () -> {
          check(!dialog.isShowing(), "short, moved and cancelled holds");
          event(ACTION_DOWN, 962, 2214);
        });
    await("long press", () -> dialog != null && dialog.isShowing());
    ui(
        () -> {
          event(ACTION_UP, 962, 2214);
          check(((CheckBox) setting("Object outlines")).isChecked(), "outlines after rotation");
          ((RadioButton) dialog.findViewById(105)).performClick();
        });
    narrowPanel();
    exerciseUpdates();
    ui(() -> dialog.getButton(AlertDialog.BUTTON_POSITIVE).performClick());
    await(
        "play timer",
        () -> hasWindowFocus() && minutes == 5 && !resting() && view.getKeepScreenOn());
    ui(
        () -> {
          check(prefs.getLong("deadline", 0) == deadline, "timer saved");
          deadline = System.currentTimeMillis() + 120;
          refresh();
        });
    await("sleep", () -> resting() && !view.getKeepScreenOn());
    ui(() -> tap(120, 1970));
    Thread.sleep(180);
    check(prefs.getInt("board", -1) == 6, "sleep ignores tabs");
    ui(() -> event(ACTION_DOWN, 962, 2214));
    await("sleep gear", () -> dialog.isShowing());
    ui(
        () -> {
          event(ACTION_UP, 962, 2214);
          dialog.getButton(AlertDialog.BUTTON_NEUTRAL).performClick();
        });
    await("parent exit", () -> destroyed && isFinishing());
  }

  void check(boolean condition, String reason) {
    if (!condition) throw new AssertionError(reason);
  }

  void touch(int action, int[] ids, float... positions) {
    long now = SystemClock.uptimeMillis();
    MotionEvent.PointerProperties[] props = new MotionEvent.PointerProperties[ids.length];
    MotionEvent.PointerCoords[] coords = new MotionEvent.PointerCoords[ids.length];
    for (int i = 0; i < ids.length; i++) {
      props[i] = new MotionEvent.PointerProperties();
      props[i].id = ids[i];
      props[i].toolType = MotionEvent.TOOL_TYPE_FINGER;
      coords[i] = new MotionEvent.PointerCoords();
      coords[i].x = positions[i * 2];
      coords[i].y = positions[i * 2 + 1];
      coords[i].pressure = 1;
    }
    MotionEvent ev =
        MotionEvent.obtain(
            now,
            now,
            action,
            ids.length,
            props,
            coords,
            0,
            0,
            1,
            1,
            0,
            0,
            android.view.InputDevice.SOURCE_TOUCHSCREEN,
            0);
    try {
      view.dispatchTouchEvent(ev);
    } finally {
      ev.recycle();
    }
  }

  void event(int action, float x, float y) {
    touch(action, new int[] {3}, x, y);
  }

  void tap(float x, float y) {
    drag(x, y, x, y);
  }

  void drag(float x, float y, float u, float v) {
    event(MotionEvent.ACTION_DOWN, x, y);
    event(MotionEvent.ACTION_MOVE, u, v);
    event(MotionEvent.ACTION_UP, u, v);
  }
}
