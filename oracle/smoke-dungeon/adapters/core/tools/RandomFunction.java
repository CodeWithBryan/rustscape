package core.tools;

import oracle.W;

/** Adapter: random(n) answers the case's next declared draw; the draw is recorded. */
public final class RandomFunction {
    public static int random(int maxValue) {
        int value = W.random(maxValue);
        W.emit("random", maxValue, value);
        return value;
    }
}
