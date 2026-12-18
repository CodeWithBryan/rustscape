package oracle;

import core.game.system.task.Pulse;
import core.game.world.map.Location;
import java.util.ArrayList;
import java.util.HashMap;
import java.util.List;
import java.util.Map;
import org.json.simple.JSONArray;
import org.json.simple.JSONObject;

/** The recording world: the declared case state, the trace and the objects the driver calls back. */
public final class W {
    public static JSONObject state;
    public static JSONArray trace = new JSONArray();
    public static JSONArray registrations = new JSONArray();
    public static final Map<String, Object> handlers = new HashMap<>();
    public static final Map<Integer, Object> ifaceOn = new HashMap<>();
    public static final Map<Integer, Object> ifaceOpen = new HashMap<>();
    /** The scripts queueScript was given, by "sI", and the pulses submitted, by "kI". */
    public static final List<kotlin.jvm.functions.Function1<Integer, Boolean>> scripts = new ArrayList<>();
    public static final List<Pulse> pulses = new ArrayList<>();

    @SuppressWarnings("unchecked")
    public static void emit(Object... args) {
        JSONArray a = new JSONArray();
        for (Object o : args) a.add(o);
        trace.add(a);
    }

    @SuppressWarnings("unchecked")
    public static void register(Object... args) {
        JSONArray a = new JSONArray();
        for (Object o : args) a.add(o);
        registrations.add(a);
    }

    @SuppressWarnings("unchecked")
    public static JSONArray ints(int[] values) {
        JSONArray a = new JSONArray();
        for (int v : values) a.add(v);
        return a;
    }

    @SuppressWarnings("unchecked")
    public static JSONArray strings(String[] values) {
        JSONArray a = new JSONArray();
        for (String v : values) a.add(v);
        return a;
    }

    @SuppressWarnings("unchecked")
    public static JSONArray loc(Location l) {
        if (l == null) return null;
        JSONArray a = new JSONArray();
        a.add(l.getX());
        a.add(l.getY());
        a.add(l.getZ());
        return a;
    }

    public static Location toLoc(Object o) {
        JSONArray a = (JSONArray) o;
        return new Location(num(a.get(0)), num(a.get(1)), num(a.get(2)));
    }

    public static int num(Object o) {
        return ((Number) o).intValue();
    }

    /** The case's "levels" ("static", "dynamic", "boost") by skill: 1 for a missing level, 0 for a missing boost. */
    public static int level(String kind, int skill) {
        Object all = ((JSONObject) state.get("levels")).get(kind);
        Object v = all == null ? null : ((JSONObject) all).get(Integer.toString(skill));
        return v == null ? (kind.equals("boost") ? 0 : 1) : num(v);
    }

    private static JSONObject attrs() {
        Object o = state.get("attrs");
        if (o == null) {
            o = new JSONObject();
            state.put("attrs", o);
        }
        return (JSONObject) o;
    }

    @SuppressWarnings("unchecked")
    public static <T> T attr(String key, T def) {
        emit("get_attribute", "p", key, def);
        Object v = attrs().containsKey(key) ? attrs().get(key) : def;
        if (v instanceof Long) v = ((Long) v).intValue();
        return (T) v;
    }

    @SuppressWarnings("unchecked")
    public static void setAttr(String key, Object value) {
        attrs().put(key, value);
        emit("set_attribute", "p", key, value);
    }

    public static String script(kotlin.jvm.functions.Function1<Integer, Boolean> s) {
        scripts.add(s);
        return "s" + (scripts.size() - 1);
    }

    public static String keep(Pulse p) {
        pulses.add(p);
        return "k" + (pulses.size() - 1);
    }

    private W() {}
}
