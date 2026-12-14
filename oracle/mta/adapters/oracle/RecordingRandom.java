package oracle;

/** Collections.shuffle's private generator, seeded by the case; its draws are recorded. */
public final class RecordingRandom extends java.util.Random {
    public RecordingRandom(long seed) { super(seed); }
    @Override public int nextInt(int bound) { int v = super.nextInt(bound); W.emit("shuffle", bound, v); return v; }
}
