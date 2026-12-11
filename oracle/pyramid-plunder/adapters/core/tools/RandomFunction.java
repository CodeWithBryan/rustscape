package core.tools;
import oracle.W;
/**
 * Adapter: RANDOM's nextInt and nextDouble are recorded and answered from the case's declared draws, in order;
 * random(int), random(int, int) and roll(int) are the original's bodies over it.
 */
public final class RandomFunction {
    public static final java.util.Random RANDOM = new java.util.Random() {
        @Override public int nextInt(int bound) { W.emit("nextInt", bound); return W.draw().intValue(); }
        @Override public double nextDouble() { W.emit("nextDouble"); return W.draw().doubleValue(); }
    };
    public static final int random(int a, int b) {
        final int n = Math.abs(b - a);
        return Math.min(a, b) + (n == 0 ? 0 : random(n));
    }
    public static boolean roll(int chance) {
        if (chance <= 1) return true;
        return random(chance) == 1;
    }
    public static final int random(int maxValue) {
        if (maxValue <= 0) {
            return 0;
        }
        return RANDOM.nextInt(maxValue);
    }
}
