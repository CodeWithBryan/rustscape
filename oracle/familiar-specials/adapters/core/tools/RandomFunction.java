package core.tools;
import oracle.W;
public final class RandomFunction {
    public static int random(int maxValue) { return W.draw("random", maxValue); }
    public static int random(int a, int b) { W.emit("random_range", a, b); org.json.simple.JSONArray d = (org.json.simple.JSONArray) W.state.get("draws"); return ((Number) d.remove(0)).intValue(); }
    public static boolean roll(int chance) { throw new UnsupportedOperationException(); }
    public static int randomize(int value) { return W.draw("randomize", value); }
}
