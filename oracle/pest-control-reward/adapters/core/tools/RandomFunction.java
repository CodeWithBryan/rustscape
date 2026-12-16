package core.tools;

/** Adapter: random(a, b) answers the case's declared draws (recorded). */
public final class RandomFunction {
    public static int random(int a, int b) { return oracle.W.random(a, b); }
}
