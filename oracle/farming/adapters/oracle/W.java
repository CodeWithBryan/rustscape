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
    /** RandomFunction.RANDOM: each draw is the case's next declared one. */
    public static final class Draws extends java.util.Random {
        @Override public int nextInt(int bound) {
            JSONArray draws = (JSONArray) state.get("draws");
            if (draws.isEmpty()) throw new IllegalStateException("draws exhausted");
            int v = Math.floorMod(((Number) draws.remove(0)).intValue(), bound);
            emit("random", bound, v);
            return v;
        }
    }

    public static JSONObject state;
    public static JSONArray trace;
    /** The player's timers by class (getOrStartTimer). */
    public static final Map<Class<?>, Object> timers = new HashMap<>();
    /** The patch definitions every case shares (FarmingPatch's companion reads them once). */
    public static JSONObject defs;

    @SuppressWarnings("unchecked")
    public static void emit(String name, Object... args) {
        JSONArray row = new JSONArray();
        row.add(name);
        for (Object a : args) row.add(a);
        trace.add(row);
    }
    public static String bits(double value) { return String.format("d:%016x", Double.doubleToRawLongBits(value)); }
    public static int number(String key) { return ((Number) state.get(key)).intValue(); }
    public static long now() { return ((Number) state.get("clock")).longValue(); }

    public static int varbit(int id) {
        Object v = ((JSONObject) state.get("varbits")).get(Integer.toString(id));
        return v == null ? 0 : ((Number) v).intValue();
    }
    @SuppressWarnings("unchecked")
    public static void setVarbit(int id, int value, boolean save) {
        ((JSONObject) state.get("varbits")).put(Integer.toString(id), (long) value);
        emit("setVarbit", id, value, save);
    }

    private static JSONObject def(int id) {
        return (JSONObject) ((JSONObject) defs.get("nodes")).get(Integer.toString(id));
    }
    public static String defName(int id) {
        JSONObject node = def(id);
        if (node != null) return (String) node.get("name");
        Object name = ((JSONObject) defs.get("names")).get(Integer.toString(id));
        return name == null ? "null" : (String) name;
    }
    public static int defVarbit(int id) {
        JSONObject node = def(id);
        return node == null ? -1 : ((Number) node.get("varbit")).intValue();
    }
    public static int[] defChildren(int id) {
        JSONObject node = def(id);
        if (node == null || node.get("children") == null) return null;
        JSONArray children = (JSONArray) node.get("children");
        int[] out = new int[children.size()];
        for (int i = 0; i < out.length; i++) out[i] = ((Number) children.get(i)).intValue();
        return out;
    }
}
