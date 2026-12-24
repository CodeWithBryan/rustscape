package kotlin.internal.jdk8;

/**
 * Shadows the standard library's JDK 8 platform implementations (the kit's build comes before the stdlib on the class
 * path): only defaultPlatformRandom differs, so Random.Default (kotlin.random.Random's companion, unseeded
 * ThreadLocalRandom in the original) is recorded instead. nextInt(from, until) is recorded as "kotlinRandomRange" (from,
 * until) and answered from + the case's next "kdraws" entry (content.global.dialogue.KotlinRandomDraws: 0 once they are
 * used up); every other draw throws. Natively a generator separate from RandomFunction.RANDOM. Not a port of the class.
 */
public class JDK8PlatformImplementations extends kotlin.internal.PlatformImplementations {
    @Override
    public kotlin.random.Random defaultPlatformRandom() {
        return new kotlin.random.Random() {
            @Override
            public int nextBits(int bitCount) { throw new IllegalStateException("Random.Default.nextBits(" + bitCount + ") is not modelled"); }
            @Override
            public int nextInt(int from, int until) {
                oracle.Rec.emit("kotlinRandomRange", from, until);
                return from + content.global.dialogue.KotlinRandomDraws.INSTANCE.next();
            }
        };
    }
}
