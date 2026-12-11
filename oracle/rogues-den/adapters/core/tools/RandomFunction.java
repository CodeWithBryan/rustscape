package core.tools;
import oracle.W;
/** Adapter: each draw is recorded with its bound(s) and answered from the case's declared draws, in order. */
public final class RandomFunction {
    public static int random(int maxValue) { W.emit("random", maxValue); return W.draw(); }
    public static int random(int a, int b) { W.emit("randomRange", a, b); return W.draw(); }
}
