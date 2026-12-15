package oracle;

import java.util.HashMap;
import java.util.Map;
import org.json.simple.JSONArray;
import org.json.simple.JSONObject;

/**
 * The recording world of one case: every adapter member records its call here and answers from the case's declared
 * state (service inputs, not ports): the players, "ticks" (GameWorld.ticks), "names" (item names by id) and
 * "rolls" (RandomFunction.getRandom draws).
 */
public final class W {
    public static JSONObject state;
    public static JSONArray trace;
    public static int ticks;
    private static int rolled;
    /** The listeners' handlers by "on:<id or *>:<type>:<option>". */
    public static final Map<String, Object> handlers = new HashMap<>();
    /** DialogueInterpreter's plugins by key. */
    public static final Map<Integer, core.game.dialogue.DialoguePlugin> dialogues = new HashMap<>();
    public static int npcs;

    public static void reset(JSONObject s) {
        state = s;
        ticks = s.get("ticks") == null ? 0 : ((Number) s.get("ticks")).intValue();
        rolled = 0;
        handlers.clear();
        dialogues.clear();
        npcs = 0;
    }

    @SuppressWarnings("unchecked")
    public static void emit(String name, Object... args) {
        JSONArray row = new JSONArray();
        row.add(name);
        for (Object a : args) {
            if (a instanceof java.util.List) {
                JSONArray list = new JSONArray();
                list.addAll((java.util.List<Object>) a);
                row.add(list);
            } else row.add(a);
        }
        trace.add(row);
    }

    @SuppressWarnings("unchecked")
    public static JSONArray lines(String... lines) {
        JSONArray a = new JSONArray();
        for (String l : lines) a.add(l);
        return a;
    }

    public static String bits(double value) { return String.format("d:%016x", Double.doubleToRawLongBits(value)); }

    public static int random(int bound) {
        Object v = state.get("rolls");
        JSONArray rolls = v == null ? new JSONArray() : (JSONArray) v;
        int r = rolled < rolls.size() ? ((Number) rolls.get(rolled++)).intValue() : 0;
        emit("random", bound, r);
        return r;
    }
    public static String name(int id) {
        Object names = state.get("names");
        Object v = names == null ? null : ((JSONObject) names).get(Integer.toString(id));
        return v == null ? "null" : (String) v;
    }
    @SuppressWarnings("unchecked")
    public static JSONArray loc(core.game.world.map.Location l) {
        if (l == null) return null;
        JSONArray a = new JSONArray();
        a.add(l.getX());
        a.add(l.getY());
        a.add(l.getZ());
        return a;
    }
}
