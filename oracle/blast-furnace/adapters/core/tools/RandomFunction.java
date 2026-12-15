package core.tools;

import oracle.W;

/** Adapter: declared draws; roll is the original's body. */
public final class RandomFunction {
    public static int random(int maxValue) {
        return W.draw(maxValue);
    }

    public static boolean roll(int chance) {
        if (chance <= 1) return true;
        return random(chance) == 1;
    }

    public static boolean nextBool() {
        return W.drawBool();
    }
}
