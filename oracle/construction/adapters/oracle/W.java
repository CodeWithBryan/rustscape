package oracle;

import org.json.simple.JSONArray;
import org.json.simple.JSONObject;

/**
 * The recording world of one case. Answers come from the case's declared
 * state; they are service inputs, not ports of the original subsystems.
 */
public final class W {
    public static JSONObject state = new JSONObject();
    public static JSONArray trace = new JSONArray();

    private W() {}

    @SuppressWarnings("unchecked")
    public static void emit(String name, Object... args) {
        JSONArray e = new JSONArray();
        e.add(name);
        for (Object a : args) e.add(a instanceof Integer ? Long.valueOf((Integer) a) : a);
        trace.add(e);
    }

    /** An adapter member this corpus does not reach. */
    public static RuntimeException unreached(String what) {
        return new UnsupportedOperationException("adapter: " + what + " is outside this corpus");
    }

    public static int level(int skill) {
        Object levels = state.get("levels");
        if (levels instanceof JSONObject) {
            Object v = ((JSONObject) levels).get(String.valueOf(skill));
            if (v != null) return ((Number) v).intValue();
        }
        return skill == 3 ? 10 : 1;
    }
}
