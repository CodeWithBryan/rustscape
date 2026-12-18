package core.tools;

import java.util.Random;

/** Adapter: RANDOM is seeded with the case's "seed"; random(int) (recorded) and random(int, int) are the
 * original's (pinned text). */
public final class RandomFunction {
    public static final Random RANDOM = new Random(oracle.W.num(oracle.W.state.get("seed")));

    /* RANDOM_RANGE */

    /* RANDOM_INT */

    private RandomFunction() {}
}
