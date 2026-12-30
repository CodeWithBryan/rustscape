package core.tools;
/** Adapter: random(maxValue) is recorded and answers the case's next "draws" value (0 once they are used up). */
public final class RandomFunction {
    public static int random(int maxValue) {
        oracle.W.emit("random", maxValue);
        org.json.simple.JSONArray draws = (org.json.simple.JSONArray) oracle.W.state.get("draws");
        if (draws == null || draws.isEmpty()) return 0;
        return ((Number) draws.remove(0)).intValue();
    }
}
