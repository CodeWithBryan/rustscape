package oracle;

import core.game.component.Component;
import core.game.dialogue.DialogueFile;
import core.game.interaction.OptionHandler;
import core.game.system.task.Pulse;
import core.game.world.map.Location;
import java.util.ArrayList;
import java.util.List;
import org.json.simple.JSONArray;
import org.json.simple.JSONObject;

/** The recording world: the declared case state, the trace and the objects the driver calls back. */
public final class W {
    public static JSONObject state;
    public static JSONArray trace = new JSONArray();
    public static OptionHandler handler;
    public static DialogueFile file;
    public static Component overlay;
    public static final List<Pulse> pulses = new ArrayList<>();

    @SuppressWarnings("unchecked")
    public static void emit(Object... args) {
        JSONArray a = new JSONArray();
        for (Object o : args) a.add(o);
        trace.add(a);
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

    private static JSONObject attrs() {
        Object o = state.get("attrs");
        if (o == null) {
            o = new JSONObject();
            state.put("attrs", o);
        }
        return (JSONObject) o;
    }

    @SuppressWarnings("unchecked")
    public static <T> T attr(String who, String key, T def) {
        emit("get_attribute", who, key, def);
        Object v = attrs().containsKey(key) ? attrs().get(key) : def;
        if (v instanceof Long) v = ((Long) v).intValue();
        return (T) v;
    }

    @SuppressWarnings("unchecked")
    public static void setAttr(String who, String key, Object value) {
        attrs().put(key, value);
        emit("set_attribute", who, key, value);
    }

    public static void removeAttr(String who, String key) {
        attrs().remove(key);
        emit("remove_attribute", who, key);
    }

    public static String keep(Pulse p) {
        pulses.add(p);
        return "k" + (pulses.size() - 1);
    }

    private W() {}
}
