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
    /** DialogueInterpreter.add: the registered plugins by key. */
    public static Map<Integer, core.game.dialogue.DialoguePlugin> dialogues = new HashMap<>();
    /** ComponentDefinition.setPlugin: the plugins by interface. */
    public static Map<Integer, core.game.component.ComponentPlugin> components = new HashMap<>();
    /** PulseManager.run: the pulse last run. */
    public static core.game.system.task.Pulse pulse;

    @SuppressWarnings("unchecked")
    public static void emit(String name, Object... args) {
        JSONArray row = new JSONArray();
        row.add(name);
        for (Object a : args) {
            if (a instanceof Object[]) {
                JSONArray inner = new JSONArray();
                for (Object b : (Object[]) a) inner.add(b);
                row.add(inner);
            } else {
                row.add(a);
            }
        }
        trace.add(row);
    }
    public static boolean flag(String key) { return Boolean.TRUE.equals(state.get(key)); }
    public static int number(String key) {
        Object n = state.get(key);
        return n == null ? 0 : ((Number) n).intValue();
    }
    @SuppressWarnings("unchecked")
    public static void put(String key, Object value) { state.put(key, value); }
    /** A declared map's entry (an id or skill as a string key), 0 when absent. */
    public static int entry(String map, int key) {
        Object m = state.get(map);
        if (m == null) return 0;
        Object n = ((JSONObject) m).get(String.valueOf(key));
        return n == null ? 0 : ((Number) n).intValue();
    }
    @SuppressWarnings("unchecked")
    public static void setEntry(String map, int key, int value) {
        JSONObject m = (JSONObject) state.get(map);
        if (m == null) {
            m = new JSONObject();
            state.put(map, m);
        }
        m.put(String.valueOf(key), (long) value);
    }
    /** The next value of a declared list (random draws, signs); fails when the list is spent. */
    public static Object next(String list) {
        JSONArray l = (JSONArray) state.get(list);
        if (l == null || l.isEmpty()) throw new IllegalStateException("no " + list + " left");
        return l.remove(0);
    }
}
