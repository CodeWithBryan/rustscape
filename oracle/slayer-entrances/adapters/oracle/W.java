package oracle;

import core.game.global.action.DigAction;
import core.game.interaction.OptionHandler;
import core.game.world.map.Location;
import java.util.ArrayList;
import java.util.List;
import org.json.simple.JSONArray;
import org.json.simple.JSONObject;

/**
 * The recording world of one case. Answers come from the case's declared
 * state; they are service inputs, not ports of the original subsystems.
 */
public final class W {
    /** What the last registration made: [id, key] and ["dig", tile] rows, the handler and the dig actions. */
    public static JSONArray registrations = new JSONArray();
    public static OptionHandler handler;
    public static final List<DigAction> digs = new ArrayList<>();
    public static JSONObject state;
    public static JSONArray trace;

    @SuppressWarnings("unchecked")
    public static void emit(String name, Object... args) {
        JSONArray row = new JSONArray();
        row.add(name);
        for (Object a : args) row.add(a);
        trace.add(row);
    }
    @SuppressWarnings("unchecked")
    public static void register(int id, String key, OptionHandler plugin) {
        JSONArray row = new JSONArray();
        row.add(id); row.add(key);
        registrations.add(row);
        handler = plugin;
    }
    @SuppressWarnings("unchecked")
    public static void dig(Location l, DigAction action) {
        JSONArray row = new JSONArray();
        row.add("dig"); row.add(tile(l));
        registrations.add(row);
        digs.add(action);
    }
    public static boolean flag(String key) { return Boolean.TRUE.equals(state.get(key)); }
    private static String key(Location l) { return l.getX() + "," + l.getY() + "," + l.getZ(); }
    public static Integer object(Location l) {
        Object id = ((JSONObject) state.get("objects")).get(key(l));
        return id == null ? null : ((Number) id).intValue();
    }
    @SuppressWarnings("unchecked")
    public static void put(Location l, int id) { ((JSONObject) state.get("objects")).put(key(l), (long) id); }
    @SuppressWarnings("unchecked")
    public static JSONArray tile(Location l) {
        JSONArray at = new JSONArray();
        at.add(l.getX()); at.add(l.getY()); at.add(l.getZ());
        return at;
    }
    @SuppressWarnings("unchecked")
    public static JSONArray lines(String[] messages) {
        JSONArray out = new JSONArray();
        for (String m : messages) out.add(m);
        return out;
    }
}
