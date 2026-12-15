package oracle;

import java.util.AbstractMap;
import java.util.ArrayList;
import java.util.HashMap;
import java.util.List;
import java.util.Map;
import java.util.Set;
import org.json.simple.JSONArray;
import org.json.simple.JSONObject;

/**
 * The recording world of one case: every adapter member records its call here and answers from the case's declared
 * state (service inputs, not ports). "rolls" are RandomFunction.random(int)'s draws (an exhausted list answers
 * "rollDefault"); "npcs" holds the NPC flags by name ("attacking", "inCombat"), which the `npc` operation sets.
 */
public final class W {
    public static JSONObject state;
    public static JSONArray trace;
    private static int rolled;
    public static final List<core.game.system.task.Pulse> pulses = new ArrayList<>();
    public static final List<core.game.node.entity.npc.NPC> npcList = new ArrayList<>();
    public static final Map<String, Object> handlers = new HashMap<>();
    public static final Map<Integer, core.game.dialogue.DialoguePlugin> dialogues = new HashMap<>();
    private static final Map<String, Map<String, Boolean>> flags = new HashMap<>();

    public static void reset(JSONObject s) {
        state = s;
        rolled = 0;
        pulses.clear();
        npcList.clear();
        handlers.clear();
        dialogues.clear();
        flags.clear();
    }

    @SuppressWarnings("unchecked")
    public static void emit(String name, Object... args) {
        JSONArray row = new JSONArray();
        row.add(name);
        for (Object a : args) {
            if (a instanceof List) {
                JSONArray list = new JSONArray();
                list.addAll((List<Object>) a);
                row.add(list);
            } else row.add(a);
        }
        trace.add(row);
    }

    public static String bits(double value) { return String.format("d:%016x", Double.doubleToRawLongBits(value)); }

    public static int random(int bound) {
        JSONArray rolls = state.get("rolls") == null ? new JSONArray() : (JSONArray) state.get("rolls");
        int v = rolled < rolls.size() ? ((Number) rolls.get(rolled++)).intValue()
            : state.get("rollDefault") == null ? 0 : ((Number) state.get("rollDefault")).intValue();
        emit("random", bound, v);
        return v;
    }
    public static boolean flag(String npc, String key) {
        Map<String, Boolean> f = flags.get(npc);
        return f != null && Boolean.TRUE.equals(f.get(key));
    }
    public static void setFlag(String npc, String key, boolean v) { flags.computeIfAbsent(npc, k -> new HashMap<>()).put(key, v); }
    public static boolean ground(int id, core.game.world.map.Location l) {
        JSONArray g = (JSONArray) state.get("ground");
        if (g == null) return false;
        for (Object o : g) {
            JSONArray a = (JSONArray) o;
            if (((Number) a.get(0)).intValue() == id && ((Number) a.get(1)).intValue() == l.getX()
                && ((Number) a.get(2)).intValue() == l.getY() && ((Number) a.get(3)).intValue() == l.getZ()) return true;
        }
        return false;
    }
    @SuppressWarnings("unchecked")
    public static JSONArray loc(core.game.world.map.Location l) {
        JSONArray a = new JSONArray();
        a.add(l.getX());
        a.add(l.getY());
        a.add(l.getZ());
        return a;
    }

    /** A definition's handler map: a put records "handler", kind, id, key and keeps the handler. */
    public static final class Handlers extends AbstractMap<String, Object> {
        private final String kind;
        private final int id;
        public Handlers(String kind, int id) { this.kind = kind; this.id = id; }
        @Override public Object put(String key, Object value) {
            emit("handler", kind, id, key);
            return handlers.put(kind + ":" + id + ":" + key, value);
        }
        @Override public Set<Map.Entry<String, Object>> entrySet() { return new java.util.HashSet<>(); }
    }
}
