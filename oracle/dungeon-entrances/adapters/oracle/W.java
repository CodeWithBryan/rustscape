package oracle;

import core.game.component.ComponentPlugin;
import core.game.interaction.OptionHandler;
import core.game.world.map.Location;
import java.util.HashMap;
import java.util.Map;
import org.json.simple.JSONArray;
import org.json.simple.JSONObject;

/**
 * The recording world of one case. Answers come from the case's declared
 * state; they are service inputs, not ports of the original subsystems.
 */
public final class W {
    /** What the last registration made: [id, key] and ["component", id] rows. */
    public static JSONArray registrations = new JSONArray();
    public static final Map<Integer, ComponentPlugin> components = new HashMap<>();
    public static final Map<String, Object> attributes = new HashMap<>();
    public static JSONObject state;
    public static JSONArray trace;
    public static Location player;
    /** The option of the interaction being run (getUsedOption). */
    public static String option = "INVALID";
    public static core.game.dialogue.DialogueAction action;
    /** The script queueScript queued, for the case's "script" operations. */
    public static kotlin.jvm.functions.Function1<Integer, Boolean> script;
    /** The listener registrations: "type:id:option" to its handler. */
    public static final Map<String, kotlin.jvm.functions.Function2<Object, Object, Boolean>> listeners = new HashMap<>();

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
    }
    @SuppressWarnings("unchecked")
    public static void component(int id, ComponentPlugin plugin) {
        JSONArray row = new JSONArray();
        row.add("component"); row.add(id);
        registrations.add(row);
        components.put(id, plugin);
    }
    public static Location player() { return player; }
    /** UseWithHandler.HANDLERS: "type:id" to its handler. */
    public static final Map<String, core.game.interaction.UseWithHandler> useWith = new HashMap<>();
    @SuppressWarnings("unchecked")
    public static void useWith(int id, int type, core.game.interaction.UseWithHandler handler) {
        JSONArray row = new JSONArray();
        JSONArray allowed = new JSONArray();
        for (int a : handler.allowed) allowed.add(a);
        row.add("useWith"); row.add(id); row.add(type); row.add(allowed);
        registrations.add(row);
        useWith.put(type + ":" + id, handler);
    }
    @SuppressWarnings("unchecked")
    public static void registerNpc(int id, String key) {
        JSONArray row = new JSONArray();
        row.add("npc"); row.add(id); row.add(key);
        registrations.add(row);
    }
    @SuppressWarnings("unchecked")
    public static void listen(int[] ids, int type, java.util.List<String> options, kotlin.jvm.functions.Function2<?, ?, Boolean> handler) {
        JSONArray row = new JSONArray();
        JSONArray idList = new JSONArray();
        for (int id : ids) idList.add(id);
        JSONArray optionList = new JSONArray();
        optionList.addAll(options);
        row.add("listen"); row.add(idList); row.add(type); row.add(optionList); row.add(handler.getClass().getName());
        registrations.add(row);
        for (int id : ids) for (String o : options)
            listeners.put(type + ":" + id + ":" + o.toLowerCase(), (kotlin.jvm.functions.Function2<Object, Object, Boolean>) handler);
    }
    public static boolean held(int id) {
        Object items = state.get("inventory");
        return items != null && ((JSONArray) items).contains((long) id);
    }
    @SuppressWarnings("unchecked")
    public static JSONArray args(Object[] values) {
        JSONArray out = new JSONArray();
        for (Object v : values) out.add(v instanceof Number || v instanceof Boolean || v instanceof String ? v : String.valueOf(v));
        return out;
    }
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
