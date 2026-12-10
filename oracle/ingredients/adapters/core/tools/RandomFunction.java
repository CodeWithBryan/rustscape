package core.tools;
import oracle.W;
/** Adapter: random(maxValue) and random(a, b) are pinned text; RANDOM.nextInt records the bound and answers the case's next declared draw. */
public final class RandomFunction {
    public static final class Draws {
        public int nextInt(int bound) { return W.draw(bound); }
    }
    public static final Draws RANDOM = new Draws();
    /* RANDOM_BETWEEN */
    /* RANDOM_MAX */
}
