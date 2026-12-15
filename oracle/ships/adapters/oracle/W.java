package oracle;

import java.util.HashMap;
import java.util.Map;
import org.json.simple.JSONArray;
import org.json.simple.JSONObject;

/**
 * The recording world of one case. Answers come from the case's declared
 * state; they are service inputs, not ports of the original subsystems.
 */
public final class W {
    public static JSONObject state;
    public static JSONArray trace;
    /** DialoguePlugin.init: the registered plugins by key. */
    public static Map<Integer, core.game.dialogue.DialoguePlugin> dialogues = new HashMap<>();
    /** The InteractionListener handlers by "TYPE|id|option" or "TYPE|option". */
    public static Map<String, Object> handlers = new HashMap<>();
    /** NPCDefinition/SceneryDefinition handlers: the handler by "npc|id|key" or "scenery|id|key". */
    public static Map<String, Object> options = new HashMap<>();
    /** PulseManager.run: the pulse last run. */
    public static core.game.system.task.Pulse pulse;
    /** openDialogue(player, file, ...): the file last opened. */
    public static core.game.dialogue.DialogueFile file;

    @SuppressWarnings("unchecked")
    public static void emit(String name, Object... args) {
        JSONArray row = new JSONArray();
        row.add(name);
        for (Object a : args) row.add(json(a));
        trace.add(row);
    }
    @SuppressWarnings("unchecked")
    private static Object json(Object a) {
        if (!(a instanceof Object[])) return a;
        JSONArray inner = new JSONArray();
        for (Object b : (Object[]) a) inner.add(json(b));
        return inner;
    }
    public static boolean flag(String key) { return Boolean.TRUE.equals(state.get(key)); }
    public static int number(String key) {
        Object n = state.get(key);
        return n == null ? 0 : ((Number) n).intValue();
    }
    /** A declared map's entry (an id or a key as a string), 0 when absent. */
    public static int entry(String map, String key) {
        Object m = state.get(map);
        if (m == null) return 0;
        Object n = ((JSONObject) m).get(key);
        return n == null ? 0 : ((Number) n).intValue();
    }
    public static boolean has(String map, String key) {
        Object m = state.get(map);
        return m != null && Boolean.TRUE.equals(((JSONObject) m).get(key));
    }
    @SuppressWarnings("unchecked")
    public static void setEntry(String map, String key, Object value) {
        JSONObject m = (JSONObject) state.get(map);
        if (m == null) {
            m = new JSONObject();
            state.put(map, m);
        }
        m.put(key, value);
    }
}
