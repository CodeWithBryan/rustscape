package core.tools;
import oracle.W;
/** Adapter: random(a, b) answers the case's next `rolls` entry (min(a, b) without one), recorded. */
public final class RandomFunction {
    public static int random(int a, int b) {
        org.json.simple.JSONArray rolls = (org.json.simple.JSONArray) W.state.get("rolls");
        int v = rolls == null || rolls.isEmpty() ? Math.min(a, b) : ((Number) rolls.remove(0)).intValue();
        W.emit("random", a, b, v);
        return v;
    }
}
