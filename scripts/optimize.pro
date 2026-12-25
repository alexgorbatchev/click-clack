-keep public class com.alexgorbatchev.clickclack.Game {
    public <init>();
    native <methods>;
    void remember(int,int,int);
    void feedback(java.lang.String,boolean);
    void gpuStatus(int);
    void firstFrame();
    void openPanel();
    void updateStatus(java.lang.String,java.lang.String,java.lang.String,java.lang.String,int);
}
# Rust loads the bridge by name and registers its listener at runtime.
-keep class io.github.alexgorbatchev.updater.NativeBridge {
    static *** start(android.app.Activity);
    native <methods>;
}
-keep class io.github.alexgorbatchev.updater.Updater {
    public void check();
    public void install();
    public void cancel();
}
-keepattributes SourceFile,LineNumberTable
