package oracle;

import java.util.ArrayList;
import java.util.IdentityHashMap;
import java.util.HashMap;
import java.util.List;
import java.util.Map;
import org.json.simple.JSONArray;
import org.json.simple.JSONObject;

/**
 * The recording world of one case: every adapter member records its call here and answers from the case's declared
 * state (service inputs, not ports). Draws: "rolls" (RandomFunction.random(int)), "doubles"
 * (RandomFunction.random(double, double)), "tables" (rollWeightedChanceTable's item id), "kints" and "kbools"
 * (Kotlin's Random.Default nextInt(bound) and nextBoolean), "replaces" (SceneryBuilder.replace's answer); an exhausted
 * list answers the state's default ("rollDefault", "kintDefault", false, true).
 */
public final class W {
    public static JSONObject state;
    public static JSONArray trace;
    public static int ticks;
    private static int rolled, doubled, tabled, kinted, kbooled, replaced, regions;
    /** The world pulser's pulses, in submission order. */
    public static final List<core.game.system.task.Pulse> pulses = new ArrayList<>();
    public static final Map<String, Object> handlers = new HashMap<>();
    public static final Map<Object, Integer> serials = new IdentityHashMap<>();
    public static int npcs;
    /** DialogueInterpreter's plugins by key. */
    public static final Map<Integer, core.game.dialogue.DialoguePlugin> dialogues = new HashMap<>();

    public static void reset(JSONObject s) {
        state = s;
        ticks = ((Number) s.get("ticks")).intValue();
        rolled = doubled = tabled = kinted = kbooled = replaced = regions = 0;
        pulses.clear();
        handlers.clear();
        serials.clear();
        npcs = 0;
        dialogues.clear();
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

    /** The serial of a session (its creation order in the case), as the attribute rows show it. */
    public static String serial(Object o, String kind) {
        Integer n = serials.get(o);
        if (n == null) {
            n = serials.size();
            serials.put(o, n);
        }
        return kind + "#" + n;
    }

    private static JSONArray list(String key) {
        Object v = state.get(key);
        return v == null ? new JSONArray() : (JSONArray) v;
    }
    private static int def(String key, int d) {
        Object v = state.get(key);
        return v == null ? d : ((Number) v).intValue();
    }

    public static int random(int bound) {
        JSONArray rolls = list("rolls");
        int v = rolled < rolls.size() ? ((Number) rolls.get(rolled++)).intValue() : def("rollDefault", 0);
        emit("random", bound, v);
        return v;
    }
    public static double randomDouble(double a, double b) {
        JSONArray d = list("doubles");
        double v = doubled < d.size() ? ((Number) d.get(doubled++)).doubleValue() : 0.0;
        emit("randomDouble", bits(a), bits(b), bits(v));
        return v;
    }
    public static int table(int size) {
        JSONArray t = list("tables");
        int v = tabled < t.size() ? ((Number) t.get(tabled++)).intValue() : 0;
        emit("rollTable", size, v);
        return v;
    }
    public static int kint(int bound) {
        JSONArray k = list("kints");
        int v = kinted < k.size() ? ((Number) k.get(kinted++)).intValue() : def("kintDefault", 0);
        emit("kotlinInt", bound, v);
        return v;
    }
    public static boolean kbool() {
        JSONArray k = list("kbools");
        boolean v = kbooled < k.size() && (Boolean) k.get(kbooled++);
        emit("kotlinBool", v);
        return v;
    }
    public static boolean replace() {
        JSONArray r = list("replaces");
        return replaced < r.size() ? (Boolean) r.get(replaced++) : true;
    }
    /** The next DynamicRegion's base, from "bases" ([x, y] each). */
    public static int[] base() {
        JSONArray b = list("bases");
        JSONArray v = (JSONArray) b.get(regions++);
        return new int[] { ((Number) v.get(0)).intValue(), ((Number) v.get(1)).intValue() };
    }
    public static boolean flag(String key) { return Boolean.TRUE.equals(state.get(key)); }
    public static String name(int id) {
        Object names = state.get("names");
        Object v = names == null ? null : ((JSONObject) names).get(Integer.toString(id));
        return v == null ? "null" : (String) v;
    }
    @SuppressWarnings("unchecked")
    public static JSONArray loc(core.game.world.map.Location l) {
        JSONArray a = new JSONArray();
        a.add(l.getX());
        a.add(l.getY());
        a.add(l.getZ());
        return a;
    }
}
