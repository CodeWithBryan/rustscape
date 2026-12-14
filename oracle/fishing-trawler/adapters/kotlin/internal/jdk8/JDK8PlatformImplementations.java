package kotlin.internal.jdk8;

/**
 * Adapter shadowing the standard library's JDK 8 platform implementations (it comes before the stdlib on the class
 * path): only defaultPlatformRandom differs, so Random.Default (Kotlin's Array.random(), Collection.random() and
 * Random.nextBoolean() in the trawler classes) draws the case's declared "kints" and "kbools" instead of the unseeded
 * ThreadLocalRandom. Not a port of the class.
 */
public class JDK8PlatformImplementations extends kotlin.internal.PlatformImplementations {
    @Override
    public kotlin.random.Random defaultPlatformRandom() {
        return new kotlin.random.Random() {
            @Override
            public int nextBits(int bitCount) { throw new IllegalStateException("nextBits(" + bitCount + ")"); }
            @Override
            public int nextInt(int until) { return oracle.W.kint(until); }
            @Override
            public boolean nextBoolean() { return oracle.W.kbool(); }
        };
    }
}
