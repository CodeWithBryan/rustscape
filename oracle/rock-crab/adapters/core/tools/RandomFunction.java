package core.tools;

/** Adapter: random(int) is a declared draw. */
public final class RandomFunction {
    public static int random(int bound) { return oracle.W.random(bound); }
}
