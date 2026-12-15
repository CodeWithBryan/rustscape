package core.tools;

import oracle.W;

/** Adapter: random(a, b) answers the case's next declared draw, checked to lie in [a, b); the draw is recorded. */
public final class RandomFunction {
    public static int random(int a, int b) {
        int value = W.draw();
        if (value < Math.min(a, b) || value >= Math.max(a, b)) throw new IllegalStateException("draw out of bound");
        W.emit("random", a, b, value);
        return value;
    }
}
