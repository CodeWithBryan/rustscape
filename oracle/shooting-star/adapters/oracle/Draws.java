package oracle;

/**
 * Kotlin's `Random.Default` for the oracle: Boot puts one in
 * `kotlin.random.Random.defaultRandom`, so `Collection.random()` and
 * `Array.random()` take the case's declared draws (the case's loader sets
 * the answer). Every other member fails: the original calls none.
 */
public final class Draws extends kotlin.random.Random {
    public static java.util.function.IntUnaryOperator answer;
    @Override public int nextBits(int bits) { throw new IllegalStateException("nextBits"); }
    @Override public int nextInt(int until) { return answer.applyAsInt(until); }
}
