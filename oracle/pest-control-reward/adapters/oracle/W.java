package oracle;

import org.json.simple.JSONArray;
import org.json.simple.JSONObject;

/**
 * The recording world of one case: every adapter member records its call here and answers from the case's declared
 * state. "points" is the player's pest points (decreased in place); "static" and "levels" map a skill id to its
 * static and current level (1 when undeclared; the current level defaults to the static one); "free" is the free
 * inventory slots; "adds" are Inventory.add's answers in order (then true); "rolls" are RandomFunction.random(a, b)'s
 * draws (then a); "notes" maps an item id to its note id (else id + 1).
 */
public final class W {
    public static JSONObject state;
    public static JSONArray trace;
    private static int points;
    private static int rolled;
    private static int added;

    public static void reset(JSONObject s) {
        state = s;
        points = num(s.get("points"), 0);
        rolled = 0;
        added = 0;
    }

    private static int num(Object o, int fail) { return o == null ? fail : ((Number) o).intValue(); }
    private static Object map(String key, int k) {
        JSONObject m = (JSONObject) state.get(key);
        return m == null ? null : m.get(Integer.toString(k));
    }

    @SuppressWarnings("unchecked")
    public static void emit(String name, Object... args) {
        JSONArray row = new JSONArray();
        row.add(name);
        for (Object a : args) {
            if (a instanceof java.util.List) {
                JSONArray l = new JSONArray();
                l.addAll((java.util.List<Object>) a);
                row.add(l);
            } else {
                row.add(a);
            }
        }
        trace.add(row);
    }

    /** An attribute value as the trace shows it: an enum constant by name. */
    public static Object show(Object v) {
        if (v instanceof Enum) return ((Enum<?>) v).name();
        return v;
    }

    public static int points() { emit("points", points); return points; }
    public static void decrease(int n) { emit("decreasePoints", n); points -= n; }
    public static int staticLevel(int skill) {
        int v = num(map("static", skill), 1);
        emit("staticLevel", skill, v);
        return v;
    }
    public static int level(int skill) {
        int v = num(map("levels", skill), num(map("static", skill), 1));
        emit("level", skill, v);
        return v;
    }
    public static int freeSlots() {
        int v = num(state.get("free"), 28);
        emit("freeSlots", v);
        return v;
    }
    public static boolean add(int id, int amount) {
        JSONArray adds = (JSONArray) state.get("adds");
        boolean v = adds != null && added < adds.size() ? (Boolean) adds.get(added++) : true;
        emit("add", id, amount, v);
        return v;
    }
    public static int random(int a, int b) {
        JSONArray rolls = (JSONArray) state.get("rolls");
        int v = rolls != null && rolled < rolls.size() ? ((Number) rolls.get(rolled++)).intValue() : a;
        emit("random", a, b, v);
        return v;
    }
    public static int noteId(int id) {
        int v = num(map("notes", id), id + 1);
        emit("noteId", id, v);
        return v;
    }
    public static int pointsNow() { return points; }
}
