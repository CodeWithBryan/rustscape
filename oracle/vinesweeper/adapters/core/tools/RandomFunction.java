package core.tools;

import oracle.W;

/** Adapter: random(n) a declared draw; random(a, b) is the original's body. */
public final class RandomFunction {
    public static final int random(int a, int b) {
        final int n = Math.abs(b - a);
        return Math.min(a, b) + (n == 0 ? 0 : random(n));
    }

    public static final int random(int maxValue) {
        if (maxValue <= 0) return 0;
        return W.draw(maxValue);
    }
}
