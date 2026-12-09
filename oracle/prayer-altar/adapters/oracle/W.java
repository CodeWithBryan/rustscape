package oracle;

import java.util.HashMap;
import java.util.Map;
import org.json.simple.JSONArray;
import org.json.simple.JSONObject;

/** The recording world of one case: answers come from the case's declared state (service inputs, not ports). */
public final class W {
    public static JSONObject state;
    public static JSONArray trace;
    public static final Map<String, Object> handlers = new HashMap<>();
    public static Object queued;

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
    public static boolean flag(String key) { return Boolean.TRUE.equals(state.get(key)); }
    /** The case's static level of the skill ("levels"), or a new character's (10 Hitpoints, 1 otherwise). */
    public static int level(int skill) {
        Object v = ((JSONObject) state.get("levels")).get(Integer.toString(skill));
        return v == null ? (skill == 3 ? 10 : 1) : ((Number) v).intValue();
    }
    public static double points() { return ((Number) state.get("prayerPoints")).doubleValue(); }
    public static int questStage(String quest) {
        Object v = ((JSONObject) state.get("questStages")).get(quest);
        return v == null ? 0 : ((Number) v).intValue();
    }
}
