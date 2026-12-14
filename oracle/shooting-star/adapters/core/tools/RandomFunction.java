package core.tools;
import oracle.W;
/** Adapter: random(int) takes the case's declared `random` draws (recorded); roll is spliced from the pinned source. */
public final class RandomFunction {
    public static final int random(int maxValue) {
        if (maxValue <= 0) {
            return 0;
        }
        int v = W.draw("random");
        W.emit("random", maxValue, v);
        return v;
    }

    /* ROLL */
}
