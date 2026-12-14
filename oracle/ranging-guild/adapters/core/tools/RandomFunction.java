package core.tools;
import oracle.W;
/** Adapter: random(max) from the case's declared "randoms", randomSign from its "signs" (true keeps the value). */
public final class RandomFunction {
    public static int random(int maxValue) {
        W.emit("random", maxValue);
        if (maxValue <= 0) return 0;
        return ((Number) W.next("randoms")).intValue();
    }
    public static int randomSign(int value) {
        W.emit("randomSign", value);
        return Boolean.TRUE.equals(W.next("signs")) ? value : -value;
    }
}
