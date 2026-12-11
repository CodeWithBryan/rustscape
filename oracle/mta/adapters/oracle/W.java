package oracle;

import org.json.simple.JSONArray;
import org.json.simple.JSONObject;

/** The recording world of one case (loaded fresh per case). Answers come from the case's declared state. */
public final class W {
    public static JSONObject state;
    public static JSONArray trace = new JSONArray();
    public static int grounds, npcs;

    @SuppressWarnings("unchecked")
    public static void emit(String name, Object... args) {
        JSONArray row = new JSONArray();
        row.add(name);
        for (Object a : args) row.add(a);
        trace.add(row);
    }
    @SuppressWarnings("unchecked")
    public static JSONArray list(Object... args) {
        JSONArray row = new JSONArray();
        for (Object a : args) row.add(a);
        return row;
    }
    public static JSONObject player(String name) { return (JSONObject) ((JSONObject) state.get("players")).get(name); }
    public static JSONObject obj(JSONObject o, String key) { return (JSONObject) o.get(key); }
    public static boolean flag(JSONObject o, String key) { return Boolean.TRUE.equals(o.get(key)); }
    public static int num(JSONObject o, String key, int fail) { Object v = o.get(key); return v == null ? fail : ((Number) v).intValue(); }
    /** RandomFunction's RANDOM.nextInt(bound): the case's next declared draw, checked against the bound. */
    public static int random(int bound) {
        JSONArray draws = (JSONArray) state.get("random");
        if (draws.isEmpty()) throw new IllegalStateException("no draw left");
        int value = ((Number) draws.remove(0)).intValue();
        if (value < 0 || value >= bound) throw new IllegalStateException("draw out of bound");
        emit("random", bound, value);
        return value;
    }
    /** A declared answer from a queue of the state. */
    public static Object next(String queue) {
        JSONArray q = (JSONArray) state.get(queue);
        if (q == null || q.isEmpty()) throw new IllegalStateException("no " + queue + " left");
        return q.remove(0);
    }
    public static String itemName(int id) {
        Object n = ((JSONObject) state.get("names")).get(String.valueOf(id));
        if (n == null) throw new IllegalStateException("no name for " + id);
        return (String) n;
    }
}
