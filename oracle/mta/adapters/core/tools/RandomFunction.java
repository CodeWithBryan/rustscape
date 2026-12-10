package core.tools;
import oracle.W;
/** Adapter: RANDOM.nextInt draws are the case's declared draws. */
public final class RandomFunction {
    public static final int random(int maxValue) { return maxValue <= 0 ? 0 : W.random(maxValue); }
    public static final int random(int a, int b) { final int n = Math.abs(b - a); return Math.min(a, b) + (n == 0 ? 0 : random(n)); }
    public static int randomize(int value) { return value < 1 ? 0 : W.random(value); }
    @SuppressWarnings("unchecked")
    public static <T> T getRandomElement(T[] array) { return (T) array[randomize(array.length)]; }
}
