package oracle;

import core.game.interaction.OptionHandler;
import core.game.node.Node;
import core.game.node.entity.player.Player;
import core.game.world.map.Location;
import java.util.ArrayList;
import java.util.List;
import kotlin.jvm.functions.Function2;
import org.json.simple.JSONArray;
import org.json.simple.JSONObject;

/**
 * The recording world of one case. Answers come from the case's declared
 * state; they are service inputs, not ports of the original subsystems.
 */
public final class W {
    /** What the last registration made: [id, key] rows, and the handler. */
    public static JSONArray registrations = new JSONArray();
    public static OptionHandler handler;
    /** The listener registrations: their rows and handlers in order. */
    public static final List<Function2<Player, Node, Boolean>> listeners = new ArrayList<>();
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
    public static void listen(int id, String type, List<String> options, Function2<Player, Node, Boolean> handler) {
        JSONArray row = new JSONArray();
        row.add(id); row.add(type);
        JSONArray names = new JSONArray();
        names.addAll(options);
        row.add(names);
        registrations.add(row);
        listeners.add(handler);
    }
    public static Location location(String key) {
        JSONArray at = (JSONArray) state.get(key);
        return Location.create(((Number) at.get(0)).intValue(), ((Number) at.get(1)).intValue(), ((Number) at.get(2)).intValue());
    }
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
    @SuppressWarnings("unchecked")
    public static JSONArray args(Object[] args) {
        JSONArray out = new JSONArray();
        for (Object a : args) {
            if (a instanceof core.game.node.entity.npc.NPC) {
                JSONArray npc = new JSONArray();
                npc.add("npc"); npc.add(((Node) a).getId()); npc.add(tile(((Node) a).getLocation()));
                out.add(npc);
            } else if (a instanceof Node) {
                JSONArray node = new JSONArray();
                node.add("scenery"); node.add(((Node) a).getId());
                out.add(node);
            } else {
                out.add(a);
            }
        }
        return out;
    }
    /** The case's level of the skill (`static` or `dynamic`: skill -> level), 1 when it names none. */
    public static int level(String kind, int skill) {
        JSONObject levels = (JSONObject) state.get(kind);
        Object value = levels == null ? null : levels.get(String.valueOf(skill));
        return value == null ? 1 : ((Number) value).intValue();
    }
    public static boolean worn(int id) {
        JSONArray worn = (JSONArray) state.get("worn");
        if (worn == null) return false;
        for (Object o : worn) if (((Number) o).intValue() == id) return true;
        return false;
    }
    public static boolean flag(String key) { return Boolean.TRUE.equals(state.get(key)); }
    public static int number(String key) { return ((Number) state.get(key)).intValue(); }
    public static String text(String key) { return (String) state.get(key); }
}
