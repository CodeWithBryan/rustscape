package core.tools;
import oracle.W;
/**
 * Adapter: RandomFunction's random(a, b) and random(max), the original's text spliced in by generate.py, over a
 * RANDOM whose nextInt(bound) is recorded and answered from the case's "draws" in turn (0 once they run out),
 * reduced modulo the bound.
 */
public final class RandomFunction {
    public static final class Draws {
        public int nextInt(int bound) {
            W.emit("nextInt", bound);
            return Math.floorMod(W.draw(), bound);
        }
    }
    public static final Draws RANDOM = new Draws();
    ORIGINAL_RANDOM_RANGE
    ORIGINAL_RANDOM_MAX
}
