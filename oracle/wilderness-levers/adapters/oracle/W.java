package oracle;

import core.game.dialogue.DialogueFile;
import core.game.dialogue.DialoguePlugin;
import core.game.interaction.OptionHandler;
import core.game.system.task.Pulse;
import core.game.world.map.Location;
import java.util.ArrayList;
import java.util.HashMap;
import java.util.List;
import java.util.Map;
import org.json.simple.JSONArray;
import org.json.simple.JSONObject;

/**
 * The recording world of one case. Answers come from the case's declared
 * state; they are service inputs, not ports of the original subsystems.
 */
public final class W {
    public static JSONObject state;
    public static JSONArray trace;
    public static Location player;
    /** What the last registration made: [id, key, handler class] and ["on", ids, type, options] rows. */
    public static JSONArray registrations = new JSONArray();
    /** The handlers by class name. */
    public static final Map<String, OptionHandler> handlers = new HashMap<>();
    /** The pulses submitted to the world pulser, in order. */
    public static final List<Pulse> pulses = new ArrayList<>();
    /** InteractionListener.on's handlers by "type:id:option". */
    public static final Map<String, kotlin.jvm.functions.Function2<core.game.node.entity.player.Player, core.game.node.Node, Boolean>> listeners = new HashMap<>();
    public static final Map<String, Object> attributes = new HashMap<>();
    /** The dialogue the driver opened and the file openDialogue was given. */
    public static DialoguePlugin dialogue;
    public static DialogueFile file;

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
        row.add(id); row.add(key); row.add(plugin.getClass().getName());
        registrations.add(row);
        handlers.put(plugin.getClass().getName(), plugin);
    }
    @SuppressWarnings("unchecked")
    public static void listen(int[] ids, int type, List<String> options, kotlin.jvm.functions.Function2<core.game.node.entity.player.Player, core.game.node.Node, Boolean> handler) {
        JSONArray row = new JSONArray();
        JSONArray idRow = new JSONArray();
        for (int id : ids) idRow.add(id);
        row.add("on"); row.add(idRow); row.add(type); row.add(new JSONArray() {{ addAll(options); }});
        registrations.add(row);
        for (int id : ids) for (String o : options) listeners.put(type + ":" + id + ":" + o.toLowerCase(), handler);
    }
    public static boolean flag(String key) { return Boolean.TRUE.equals(state.get(key)); }
    /** An argument as the trace shows it: an enum by name, a scenery as [id, tile, rotation]. */
    @SuppressWarnings("unchecked")
    public static Object value(Object v) {
        if (v instanceof Enum) return ((Enum<?>) v).name();
        if (!(v instanceof core.game.node.scenery.Scenery)) return v;
        core.game.node.scenery.Scenery s = (core.game.node.scenery.Scenery) v;
        JSONArray out = new JSONArray();
        out.add(s.getId()); out.add(tile(s.getLocation())); out.add(s.getRotation());
        return out;
    }
    @SuppressWarnings("unchecked")
    public static JSONArray args(Object[] args) {
        JSONArray out = new JSONArray();
        for (Object a : args) out.add(value(a));
        return out;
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
}
