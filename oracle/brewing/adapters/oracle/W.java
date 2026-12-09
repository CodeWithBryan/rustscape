package oracle;

import java.util.ArrayList;
import java.util.HashMap;
import java.util.List;
import java.util.Map;
import org.json.simple.JSONArray;
import org.json.simple.JSONObject;

/** The recording world of one case: answers come from the case's declared state (service inputs, not ports). */
public final class W {
    public static JSONObject state;
    public static JSONArray trace;
    public static final Map<String, Object> handlers = new HashMap<>();
    public static final List<Object> scripts = new ArrayList<>();
    public static final List<Object> timers = new ArrayList<>();
    public static final Map<String, Object> attributes = new HashMap<>();
    public static final Map<Integer, Integer> varbits = new HashMap<>();
    public static final Map<Integer, Integer> inventory = new HashMap<>();
    public static int rolled;

    @SuppressWarnings("unchecked")
    public static void reset(JSONObject s) {
        state = s;
        handlers.clear();
        scripts.clear();
        timers.clear();
        attributes.clear();
        varbits.clear();
        inventory.clear();
        rolled = 0;
        for (Object e : ((JSONObject) s.get("varbits")).entrySet()) {
            Map.Entry<String, Object> v = (Map.Entry<String, Object>) e;
            varbits.put(Integer.parseInt(v.getKey()), ((Number) v.getValue()).intValue());
        }
        for (Object e : ((JSONObject) s.get("inventory")).entrySet()) {
            Map.Entry<String, Object> v = (Map.Entry<String, Object>) e;
            inventory.put(Integer.parseInt(v.getKey()), ((Number) v.getValue()).intValue());
        }
        for (Object e : ((JSONObject) s.get("attributes")).entrySet()) {
            Map.Entry<String, Object> v = (Map.Entry<String, Object>) e;
            attributes.put(v.getKey(), v.getValue());
        }
    }

    @SuppressWarnings("unchecked")
    public static void emit(String name, Object... args) {
        JSONArray row = new JSONArray();
        row.add(name);
        for (Object a : args) {
            if (a instanceof java.util.List) {
                JSONArray list = new JSONArray();
                list.addAll((java.util.List<Object>) a);
                row.add(list);
            } else row.add(a);
        }
        trace.add(row);
    }
    public static String bits(double value) { return String.format("d:%016x", Double.doubleToRawLongBits(value)); }
    public static core.game.world.map.Location at() {
        JSONArray a = (JSONArray) state.get("at");
        return new core.game.world.map.Location(((Number) a.get(0)).intValue(), ((Number) a.get(1)).intValue(), ((Number) a.get(2)).intValue());
    }
    public static String name(int id) {
        Object v = ((JSONObject) state.get("names")).get(Integer.toString(id));
        return v == null ? "null" : (String) v;
    }
    public static int duration(int id) {
        Object v = ((JSONObject) state.get("durations")).get(Integer.toString(id));
        return v == null ? 1 : ((Number) v).intValue();
    }
    public static int roll() {
        JSONArray rolls = (JSONArray) state.get("rolls");
        if (rolled >= rolls.size()) return 1;
        return ((Number) rolls.get(rolled++)).intValue();
    }
    public static int held(int id) { return inventory.getOrDefault(id, 0); }
    public static boolean take(int id, int amount) {
        int have = held(id);
        if (have < amount) return false;
        inventory.put(id, have - amount);
        return true;
    }
    public static boolean give(int id, int amount) {
        if (Boolean.TRUE.equals(state.get("full"))) return false;
        inventory.put(id, held(id) + amount);
        return true;
    }
    public static int varbit(int id) { return varbits.getOrDefault(id, 0); }
    public static void setVarbit(int id, int value) { varbits.put(id, value); }
    public static Integer scenery(core.game.world.map.Location l) {
        Object v = ((JSONObject) state.get("scenery")).get(l.x + "," + l.y + "," + l.z);
        return v == null ? null : ((Number) v).intValue();
    }
}
