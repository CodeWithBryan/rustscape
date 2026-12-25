package core.tools;
import oracle.W;
import org.json.simple.JSONArray;
/** Adapter: RandomFunction.random, recorded with its bounds and answered from the case's "random" values in order (0 once spent). */
public final class RandomFunction {
    private static int next() {
        JSONArray r = (JSONArray) W.state.get("random");
        if (r == null || r.isEmpty()) return 0;
        return ((Number) r.remove(0)).intValue();
    }
    public static int random(int a, int b) { W.emit("random", a, b); return next(); }
    public static int random(int a) { W.emit("random", a); return next(); }
}
