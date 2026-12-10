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
}
