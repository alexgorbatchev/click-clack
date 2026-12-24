import java.nio.*;
import java.nio.file.*;
import java.util.Random;

class Sounds {
  public static void main(String[] args) throws Exception {
    String[] names = {
      "click", "rattle", "bell", "whistle", "pop", "chime", "roll", "knock", "low", "mid", "high",
      "chuff", "ratchet", "slide", "rumble", "tap", "boing", "boom", "whirr", "horn", "beep"
    };
    Random rng = new Random(82);
    for (String name : names) {
      int rate = 24000;
      int n = name.equals("ratchet") ? rate / 12 : name.equals("chuff") ? rate / 2 : rate;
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
      double air = 0;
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
              case "chuff" -> {
                air += .21 * (noise - air);
                yield (.77 * air + .1 * Math.sin(a * (153 - 170 * t)))
                    * Math.min(1, 45 * t)
                    * Math.exp(-14 * t);
              }
              case "slide" -> {
                air += .32 * (noise - air);
                yield .9 * air * Math.sin(Math.PI * Math.min(1, t / .34));
              }
              case "rumble" -> {
                air += .055 * (noise - air);
                yield (2.6 * air + .16 * Math.sin(a * (52 + 24 * t)))
                    * Math.sin(Math.PI * Math.min(1, t))
                    * 1.2;
              }
              case "tap" -> (.3 * noise + .5 * Math.sin(a * 310)) * Math.exp(-90 * t);
              case "boing" ->
                  .8
                      * Math.sin(a * 190 + 9 * Math.sin(a * 11) * Math.exp(-4 * t))
                      * Math.exp(-5 * t);
              case "boom" -> {
                air += .12 * (noise - air);
                yield 2.2 * air * Math.exp(-9 * t)
                    + .8 * Math.sin(2 * Math.PI * 14 * (1 - Math.exp(-9 * t))) * Math.exp(-7 * t);
              }
              case "whirr" -> {
                air += .2 * (noise - air);
                yield .9 * air * (1 + .6 * Math.sin(a * 23)) * Math.sin(Math.PI * t);
              }
              case "horn" ->
                  .5
                      * Math.tanh(2.4 * (Math.sin(a * 233) + .7 * Math.sin(a * 294)))
                      * Math.min(1, 30 * t)
                      * Math.min(1, 12 * Math.max(0, .55 - t));
              case "beep" ->
                  .5 * Math.sin(a * (720 + 260 * Math.signum(Math.sin(a * 9)))) * Math.exp(-7 * t);
              case "ratchet" ->
                  (.35 * noise + .4 * Math.sin(a * 1500)) * Math.exp(-160 * t)
                      + (t > .012
                          ? .23
                              * Math.sin((t - .012) * 2 * Math.PI * 820)
                              * Math.exp(-190 * (t - .012))
                          : 0);
              default -> (Math.sin(195 * a) + .4 * noise) * Math.exp(-25 * t);
            };
        wav.putShort((short) (v * 13000 * Math.min(1, i / 24.)));
      }
      Files.write(Path.of(args[0], name + ".wav"), wav.array());
    }
  }
}
