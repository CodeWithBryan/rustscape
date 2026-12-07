package core.tools;
import oracle.W;
/** Adapter: getRandom is recorded and answered by the case's next draw ("draws"), which stands in for Math.random's (int) (r * (max + 1)). */
public final class RandomFunction {
    public static int getRandom(int maxValue) {
        W.emit("random", maxValue);
        org.json.simple.JSONArray draws = W.array("draws");
        return ((Number) draws.remove(0)).intValue();
    }
}
