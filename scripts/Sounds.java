import java.nio.*;
import java.nio.file.*;
import java.util.Random;

class Sounds {
  public static void main(String[] args) throws Exception {
    String[] names = {
      "click", "rattle", "bell", "whistle", "pop", "chime", "roll", "knock", "low", "mid", "high"
    };
    Random rng = new Random(82);
    for (String name : names) {
      int rate = 24000, n = rate;
      ByteBuffer wav = ByteBuffer.allocate(44 + 2 * n).order(ByteOrder.LITTLE_ENDIAN);
      wav.putInt(0x46464952)
          .putInt(36 + 2 * n)
          .putInt(0x45564157)
          .putInt(0x20746d66)
          .putInt(16)
          .putShort((short) 1)
          .putShort((short) 1)
          .putInt(rate)
          .putInt(rate * 2)
          .putShort((short) 2)
          .putShort((short) 16)
          .putInt(0x61746164)
          .putInt(n * 2);
      for (int i = 0; i < n; i++) {
        double t = i / (double) rate, a = t * 2 * Math.PI, noise = rng.nextDouble() * 2 - 1;
        double v =
            switch (name) {
              case "click" -> (noise + Math.sin(a * 580)) * Math.exp(-65 * t);
              case "rattle" -> (noise + Math.sin(a * 280)) * Math.exp(-65 * (t % .085) - 6 * t);
              case "low", "mid", "high" -> {
                double note = name.equals("low") ? 524 : name.equals("mid") ? 660 : 784;
                yield (.78 * Math.sin(a * note)
                        + .26 * Math.sin(a * note * 2.01) * Math.exp(-6 * t)
                        + .08 * noise * Math.exp(-100 * t))
                    * Math.exp(-6 * t);
              }
              case "bell" -> (Math.sin(a * 940) + .45 * Math.sin(a * 2346)) * Math.exp(-5 * t);
              case "whistle" ->
                  (Math.sin(a * 394) + .6 * Math.sin(a * 525) + .15 * noise)
                      * Math.min(1, t * 20)
                      * Math.exp(-10 * Math.max(0, t - .35));
              case "pop" -> Math.sin(a * (250 + 680 * t)) * Math.exp(-13 * t);
              case "chime" ->
                  Math.sin(a * 658) * Math.exp(-6 * t)
                      + (t > .13
                          ? Math.sin((t - .13) * 2 * Math.PI * 988) * Math.exp(-6 * (t - .13))
                          : 0);
              case "roll" -> noise * (.25 + .15 * Math.sin(a * 31)) * Math.exp(-5 * t);
              default -> (Math.sin(195 * a) + .4 * noise) * Math.exp(-25 * t);
            };
        wav.putShort((short) (v * 13000 * Math.min(1, i / 24.)));
      }
      Files.write(Path.of(args[0], name + ".wav"), wav.array());
    }
  }
}
