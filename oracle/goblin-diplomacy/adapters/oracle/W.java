package oracle;

import core.game.activity.CutscenePlugin;
import core.game.dialogue.DialoguePlugin;
import core.game.node.entity.npc.NPC;
import core.game.node.entity.player.Player;
import core.game.system.task.Pulse;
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
    public static Player player;
    public static JSONObject state;
    public static JSONArray trace;
    /** The pulses submitted to the world pulser (and the start pulse the driver asks for), in order. */
    public static final List<Pulse> pulses = new ArrayList<>();
    /** The case's cutscene instance and its dialogue. */
    public static CutscenePlugin cutscene;
    public static DialoguePlugin dialogue;

    @SuppressWarnings("unchecked")
    public static void emit(String name, Object... args) {
        JSONArray row = new JSONArray();
        row.add(name);
        for (Object a : args) row.add(a);
        trace.add(row);
    }
    @SuppressWarnings("unchecked")
    public static JSONArray list(Object... values) {
        JSONArray row = new JSONArray();
        for (Object v : values) row.add(v);
        return row;
    }
    /** A stable name for an object the sources pass around. */
    public static Object label(Object o) {
        if (o == null) return null;
        if (o == player) return "player";
        if (o instanceof NPC) return "npc:" + ((NPC) o).getId();
        if (o == cutscene) return "cutscene";
        if (o instanceof core.game.node.scenery.Scenery) return "scenery:" + ((core.game.node.scenery.Scenery) o).getId();
        if (o instanceof core.game.node.item.Item) return "item:" + ((core.game.node.item.Item) o).getId();
        if (o instanceof CutscenePlugin) return "cutscene:other";
        if (o == dialogue) return "dialogue";
        if (o instanceof DialoguePlugin) return "dialogue:other";
        if (o instanceof Location) {
            Location l = (Location) o;
            return list(l.getX(), l.getY(), l.getZ());
        }
        if (o instanceof Boolean || o instanceof Number || o instanceof String) return o;
        return o.getClass().getName();
    }
    public static int number(String key) { return ((Number) state.get(key)).intValue(); }
    /** GameWorld.getPulser().submit: the pulse's class, delay and node checks (read by reflection), then kept. */
    @SuppressWarnings("unchecked")
    public static void submit(Pulse pulse) {
        emit("submit", pulse.getClass().getName(), pulse.getDelay(), checks(pulse), pulses.size());
        pulses.add(pulse);
    }
    @SuppressWarnings("unchecked")
    public static Object checks(Pulse pulse) {
        try {
            java.lang.reflect.Field f = Pulse.class.getDeclaredField("checks");
            f.setAccessible(true);
            Object[] nodes = (Object[]) f.get(pulse);
            if (nodes == null) return null;
            JSONArray all = new JSONArray();
            for (Object n : nodes) all.add(label(n));
            return all;
        } catch (ReflectiveOperationException e) {
            throw new IllegalStateException(e);
        }
    }
    /** A field of an object, by reflection (the driver's view of the sources' private state). */
    public static Object field(Object o, String name) {
        try {
            for (Class<?> k = o.getClass(); k != null; k = k.getSuperclass()) {
                try {
                    java.lang.reflect.Field f = k.getDeclaredField(name);
                    f.setAccessible(true);
                    return f.get(o);
                } catch (NoSuchFieldException e) {
                    // the superclass
                }
            }
            throw new NoSuchFieldException(name);
        } catch (ReflectiveOperationException e) {
            throw new IllegalStateException(e);
        }
    }
}
