package core.tools;
import oracle.W;
/** Adapter: random(int) and randomize(int) take the case's declared `random` draws (recorded with their bound). */
public final class RandomFunction {
    public static final int random(int maxValue) {
        if (maxValue <= 0) return 0;
        int v = W.draw("random");
        W.emit("random", maxValue, v);
        return v;
    }
    public static int randomize(int value) {
        if (value < 1) return 0;
        int v = W.draw("random");
        W.emit("randomize", value, v);
        return v;
    }
    @SuppressWarnings("unchecked")
    public static <T> T getRandomElement(T[] array) { return (T) array[randomize(array.length)]; }
}
