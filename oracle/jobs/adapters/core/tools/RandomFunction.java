package core.tools;

/** Adapter: random(a, b)'s body over random(max), which draws the case's declared "rolls". Not a port. */
public final class RandomFunction {
    public static final int random(int a, int b) {
        final int n = Math.abs(b - a);
        return Math.min(a, b) + (n == 0 ? 0 : random(n));
    }
    public static final int random(int maxValue) {
        if (maxValue <= 0) {
            return 0;
        }
        return oracle.W.random(maxValue);
    }
}
