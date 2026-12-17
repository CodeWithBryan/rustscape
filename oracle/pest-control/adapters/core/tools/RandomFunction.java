package core.tools;

import java.util.Random;

/** Adapter: RANDOM's nextInt and nextBoolean, random(a, b) and randomize draw the case's declared values. */
public final class RandomFunction {
    public static final Random RANDOM = new Random() {
        @Override public int nextInt(int bound) { return oracle.W.nextInt(bound); }
        @Override public boolean nextBoolean() { return oracle.W.nextBoolean(); }
    };
    public static int random(int a, int b) { return oracle.W.random(a, b); }
    public static int randomize(int value) { return oracle.W.randomize(value); }
}
