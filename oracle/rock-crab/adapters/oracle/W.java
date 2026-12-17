package oracle;

import java.util.ArrayList;
import java.util.HashMap;
import java.util.List;
import java.util.Map;
import org.json.simple.JSONArray;
import org.json.simple.JSONObject;

/**
 * The recording world of one case: every adapter member records its call here and answers from the case's declared
 * state (service inputs, not ports). "rolls" are RandomFunction.random(int)'s draws (an exhausted list answers
 * "rollDefault"); the flags ("inCombat", "invisible", "select") are kept by entity name and set by the `flags`
 * operation.
 */
public final class W {
    public static JSONObject state;
    public static JSONArray trace;
    private static int rolled;
    public static final List<core.game.node.entity.npc.NPC> npcList = new ArrayList<>();
    private static final Map<String, Map<String, Boolean>> flags = new HashMap<>();

    public static void reset(JSONObject s) {
        state = s;
        rolled = 0;
        npcList.clear();
        flags.clear();
    }

    @SuppressWarnings("unchecked")
    public static void emit(String name, Object... args) {
        JSONArray row = new JSONArray();
        row.add(name);
        for (Object a : args) row.add(a);
        trace.add(row);
    }

    public static int random(int bound) {
        JSONArray rolls = state.get("rolls") == null ? new JSONArray() : (JSONArray) state.get("rolls");
        int v = rolled < rolls.size() ? ((Number) rolls.get(rolled++)).intValue()
            : state.get("rollDefault") == null ? 0 : ((Number) state.get("rollDefault")).intValue();
        emit("random", bound, v);
        return v;
    }
    public static boolean flag(String who, String key) {
        Map<String, Boolean> f = flags.get(who);
        return f != null && Boolean.TRUE.equals(f.get(key));
    }
    public static void setFlag(String who, String key, boolean v) { flags.computeIfAbsent(who, k -> new HashMap<>()).put(key, v); }
    @SuppressWarnings("unchecked")
    public static JSONArray loc(core.game.world.map.Location l) {
        JSONArray a = new JSONArray();
        a.add(l.getX());
        a.add(l.getY());
        a.add(l.getZ());
        return a;
    }
}
