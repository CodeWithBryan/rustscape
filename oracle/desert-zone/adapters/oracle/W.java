package oracle;

import org.json.simple.JSONArray;
import org.json.simple.JSONObject;

/**
 * The recording world of one case. Answers come from the case's declared
 * state; they are service inputs, not ports of the original subsystems.
 */
public final class W {
    public static JSONObject state;
    public static JSONArray trace;
    /** The world's tick count (GameWorld.getTicks). */
    public static int ticks;

    @SuppressWarnings("unchecked")
    public static void emit(String name, Object... args) {
        JSONArray row = new JSONArray();
        row.add(name);
        for (Object a : args) row.add(a);
        trace.add(row);
    }
    /** The next declared draw from the case's "random" queue. */
    public static int draw() {
        JSONArray draws = (JSONArray) state.get("random");
        if (draws.isEmpty()) throw new IllegalStateException("no draw left");
        return ((Number) draws.remove(0)).intValue();
    }
    public static JSONObject player(String name) { return (JSONObject) ((JSONObject) state.get("players")).get(name); }
}
