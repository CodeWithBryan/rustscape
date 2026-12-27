package core.tools;

/** Adapter: random(a, b), recorded "random" and answered from the case's "draws". Not a port. */
public final class RandomFunction {
    public static int random(int a, int b) { oracle.W.emit("random", a, b); return oracle.W.draw(); }
}
