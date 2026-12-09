package core.tools;
import oracle.W;
/** Adapter: getRandom is recorded and answered by the case's next draw ("draws"), which stands in for Math.random's (int) (r * (max + 1)). */
public final class RandomFunction {
    public static int getRandom(int maxValue) {
        W.emit("random", maxValue);
        org.json.simple.JSONArray draws = W.array("draws");
        return ((Number) draws.remove(0)).intValue();
    }
    /** randomDouble(max): recorded and answered by the case's next "doubles" entry. */
    public static double randomDouble(double maxValue) {
        W.emit("randomDouble", W.bits(maxValue));
        org.json.simple.JSONArray doubles = W.array("doubles");
        return ((Number) doubles.remove(0)).doubleValue();
    }
}
