package core.tools;
/** Adapter shell around the pinned random members, spliced verbatim; RANDOM draws from the case, Math.random is recorded apart. */
public class RandomFunction {
    public static final java.util.Random RANDOM = new oracle.W.Draws();
    /* RANDOM_DOUBLE */
    /* RANDOM_RANGE */
    /** The pinned getRandom's expression over a recorded Math.random() (a generator of its own). */
    public static final int getRandom(int maxValue) {
        return (int) (oracle.W.mathRandom() * (maxValue + 1));
    }
    /* RANDOM_MAX */
}
