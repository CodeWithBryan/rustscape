package oracle;

import java.util.ArrayList;
import java.util.HashMap;
import java.util.List;
import java.util.Map;
import org.json.simple.JSONArray;
import org.json.simple.JSONObject;

/**
 * The recording world of one case: every adapter member records its call here and answers from the case's declared
 * state (service inputs, not ports): "player" (location, equipment, inventory, stage, complete, teleblocked, crafting,
 * active, attributes), "npcs" (TreeSpiritNPC's combat answers). Recording is off while a handler runs in an op that
 * only captures what it submits.
 */
public final class W {
    public static JSONObject state;
    public static JSONArray trace;
    public static boolean recording = true;
    /** The NPCs constructed, in order (their index is their name in the trace). */
    public static final List<core.game.node.entity.npc.NPC> npcs = new ArrayList<>();
    /** The registered handlers by kind ("on", "use") and the submitted pulse and task. */
    public static final Map<String, Object> handlers = new HashMap<>();
    public static core.game.system.task.Pulse pulse;
    public static kotlin.jvm.functions.Function0<?> task;

    public static void reset(JSONObject s) {
        state = s;
        npcs.clear();
        handlers.clear();
        pulse = null;
        task = null;
        recording = true;
    }

    @SuppressWarnings("unchecked")
    public static void emit(String name, Object... args) {
        if (!recording) return;
        JSONArray row = new JSONArray();
        row.add(name);
        for (Object a : args) row.add(a);
        trace.add(row);
    }

    @SuppressWarnings("unchecked")
    public static JSONArray loc(core.game.world.map.Location l) {
        if (l == null) return null;
        JSONArray a = new JSONArray();
        a.add(l.getX());
        a.add(l.getY());
        a.add(l.getZ());
        return a;
    }

    /** A node's name in the trace: "player", "npc#index", or its class's simple name. */
    public static Object name(Object node) {
        if (node instanceof core.game.node.entity.player.Player) return "player";
        if (node instanceof core.game.node.entity.npc.NPC) return "npc#" + npcs.indexOf(node);
        return node == null ? null : node.getClass().getSimpleName();
    }

    public static Object get(String key) {
        JSONObject p = (JSONObject) state.get("player");
        return p == null ? null : p.get(key);
    }
    public static boolean flag(String key) { return Boolean.TRUE.equals(get(key)); }
    public static int integer(String key, int fail) {
        Object v = get(key);
        return v == null ? fail : ((Number) v).intValue();
    }
}
