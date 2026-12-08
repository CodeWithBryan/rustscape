package core.tools;
import oracle.W;
public final class RandomFunction {
    public static int random(int maxValue) { return W.draw("random", maxValue); }
    public static int randomize(int value) { return W.draw("randomize", value); }
}
