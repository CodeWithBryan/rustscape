package oracle;

import org.json.simple.JSONArray;
import org.json.simple.JSONObject;

/**
 * The recording world of one case (one class loader per case, so every
 * static of the original starts fresh). Answers come from the case's
 * declared state; they are service inputs, not ports of the original
 * subsystems.
 */
public final class W {
    public static JSONObject state;
    public static JSONArray trace = new JSONArray();

    @SuppressWarnings("unchecked")
    public static void emit(String name, Object... args) {
        JSONArray row = new JSONArray();
        row.add(name);
        for (Object a : args) row.add(a instanceof String[] ? list((String[]) a) : a);
        trace.add(row);
    }
    @SuppressWarnings("unchecked")
    public static JSONArray list(Object[] values) {
        JSONArray out = new JSONArray();
        for (Object v : values) out.add(v);
        return out;
    }
    @SuppressWarnings("unchecked")
    public static JSONArray ints(int... values) {
        JSONArray out = new JSONArray();
        for (int v : values) out.add(v);
        return out;
    }
    public static boolean flag(String key) { return Boolean.TRUE.equals(state.get(key)); }
    public static int number(String key, int fallback) {
        Object v = state.get(key);
        return v == null ? fallback : ((Number) v).intValue();
    }
    public static JSONObject object(String key) {
        Object v = state.get(key);
        if (v == null) {
            v = new JSONObject();
            put(key, v);
        }
        return (JSONObject) v;
    }
    @SuppressWarnings("unchecked")
    public static void put(String key, Object value) { state.put(key, value); }
    /** The next declared draw of a queue; a missing one fails the case. */
    public static int draw(String queue) {
        JSONArray q = (JSONArray) object("draws").get(queue);
        if (q == null || q.isEmpty()) throw new IllegalStateException("no " + queue + " draw declared");
        return ((Number) q.remove(0)).intValue();
    }
    /** An amount of the declared map (id -> amount). */
    public static int amount(String map, int id) {
        Object v = object(map).get(Integer.toString(id));
        return v == null ? 0 : ((Number) v).intValue();
    }
    @SuppressWarnings("unchecked")
    public static void setAmount(String map, int id, int amount) {
        object(map).put(Integer.toString(id), (long) amount);
    }
    /** A declared answer of the `answers` map, the fallback without one. */
    public static boolean answer(String key, boolean fallback) {
        Object v = object("answers").get(key);
        return v == null ? fallback : Boolean.TRUE.equals(v);
    }
    /** The declared skill levels: `levels` maps the skill to [static, dynamic]. */
    public static int level(int skill, boolean dynamic) {
        Object v = object("levels").get(Integer.toString(skill));
        return v == null ? 1 : ((Number) ((JSONArray) v).get(dynamic ? 1 : 0)).intValue();
    }
    public static String bits(double value) { return String.format("d:%016x", Double.doubleToRawLongBits(value)); }
}
