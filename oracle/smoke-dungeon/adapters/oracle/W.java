package oracle;

import core.game.interaction.OptionHandler;
import org.json.simple.JSONArray;
import org.json.simple.JSONObject;

/**
 * The recording world of one case. Answers come from the case's declared
 * state; they are service inputs, not ports of the original subsystems.
 */
public final class W {
    public static JSONArray registrations = new JSONArray();
    public static OptionHandler handler;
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
    @SuppressWarnings("unchecked")
    public static void register(int id, String key, OptionHandler plugin) {
        JSONArray row = new JSONArray();
        row.add(id); row.add(key);
        registrations.add(row);
        handler = plugin;
    }
    /** A declared draw from the case's "random" queue, checked against its bound. */
    public static int random(int bound) {
        JSONArray draws = (JSONArray) state.get("random");
        if (draws.isEmpty()) throw new IllegalStateException("no draw left");
        int value = ((Number) draws.remove(0)).intValue();
        if (value < 0 || value >= bound) throw new IllegalStateException("draw out of bound");
        return value;
    }
    public static JSONObject player(String name) { return (JSONObject) ((JSONObject) state.get("players")).get(name); }
}
