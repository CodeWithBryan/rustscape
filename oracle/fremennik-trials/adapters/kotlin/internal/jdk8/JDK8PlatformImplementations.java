package kotlin.internal.jdk8;

/**
 * Shadows the standard library's JDK 8 platform implementations (the build comes before the stdlib on the class path):
 * only defaultPlatformRandom differs, so Random.Default (unseeded in the original; Collection.random() and
 * Random.nextInt draw from it) is recorded instead: nextInt(from, until) as "kotlinRandom" (from, until), answered
 * from + the case's next "kdraws" entry (0 once they are used up); every other draw throws. Not a port of the class.
 */
public class JDK8PlatformImplementations extends kotlin.internal.PlatformImplementations {
    @Override
    public kotlin.random.Random defaultPlatformRandom() {
        return new kotlin.random.Random() {
            @Override
            public int nextBits(int bitCount) { throw new IllegalStateException("Random.Default.nextBits(" + bitCount + ") is not modelled"); }
            @Override
            public int nextInt(int from, int until) {
                oracle.W.emit("kotlinRandom", from, until);
                return from + oracle.W.draw();
            }
        };
    }
}
