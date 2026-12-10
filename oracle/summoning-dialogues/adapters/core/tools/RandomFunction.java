package core.tools;
import oracle.W;
/** Declared draws, recorded. */
public final class RandomFunction {
    public static int random(int a, int b) { W.emit("random", a, b); return W.draw(); }
    public static int random(int maxValue) { W.emit("random", maxValue); return W.draw(); }
}
