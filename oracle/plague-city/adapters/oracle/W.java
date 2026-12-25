package oracle;

import java.util.ArrayList;
import java.util.HashMap;
import java.util.List;
import java.util.Map;
import org.json.simple.JSONArray;
import org.json.simple.JSONObject;

/**
 * The recording world of one case: every adapter member records its call here and answers from the case's declared
 * state (service inputs, not ports). "player": location, stage, complete, run, inventory [[id, amount]], equipment
 * ids, elsewhere (ids held in the bank or worn, for hasAnItem), freeSlots, addFails, attributes {key: value};
 * "scenery": [[id, x, y, z]] getScenery answers; "local": {distance: [npc indices]} getLocalNPCs answers; "npcs":
 * [[id, x, y, z]] the NPCs the world holds (npc#0.. before any the content makes); "base": the cutscene region's base.
 */
public final class W {
    public static JSONObject state;
    public static JSONArray trace;
    /** The NPCs, in order (their index is their name in the trace). */
    public static final List<core.game.node.entity.npc.NPC> npcs = new ArrayList<>();
    /** The registered handlers by key ("on:<id>:<option>", "use:<used>:<with>", "dig", "dest:<id>:<option>"). */
    public static final Map<String, Object> handlers = new HashMap<>();
    /** The queued scripts, in order. */
    public static final List<kotlin.jvm.functions.Function1<Integer, Boolean>> scripts = new ArrayList<>();
    /** The dialogue file openDialogue opened last, and the plugin. */
    public static Object file;
    /** Kept lambdas: the cutscene's dialogue continue action, its end actions, forceMove's callback. */
    public static final Map<String, Object> kept = new HashMap<>();
    /** The player's attributes (the "/save:" prefix stripped, as GameAttributes does). */
    public static final Map<String, Object> attributes = new HashMap<>();
    public static int stage;
    public static final List<int[]> inventory = new ArrayList<>();

    @SuppressWarnings("unchecked")
    public static void reset(JSONObject s) {
        state = s;
        npcs.clear();
        handlers.clear();
        scripts.clear();
        kept.clear();
        file = null;
        attributes.clear();
        inventory.clear();
        stage = integer("stage", 0);
        JSONObject attrs = (JSONObject) get("attributes");
        if (attrs != null) for (Object k : attrs.keySet()) attributes.put(strip((String) k), value(attrs.get(k)));
        JSONArray inv = (JSONArray) get("inventory");
        if (inv != null) for (Object o : inv) {
            JSONArray a = (JSONArray) o;
            inventory.add(new int[] {((Number) a.get(0)).intValue(), ((Number) a.get(1)).intValue()});
        }
    }

    /** JSON numbers as the Integer a Kotlin Int attribute is. */
    public static Object value(Object v) {
        return v instanceof Long ? Integer.valueOf(((Long) v).intValue()) : v;
    }
    public static String strip(String key) {
        return key.startsWith("/save:") ? key.substring(6) : key;
    }

    @SuppressWarnings("unchecked")
    public static void emit(String name, Object... args) {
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

    @SuppressWarnings("unchecked")
    public static JSONArray list(Object... items) {
        JSONArray a = new JSONArray();
        for (Object o : items) a.add(o);
        return a;
    }

    /** A node's name in the trace: "player", "npc#index", a scenery's [id, x, y, z], a location's [x, y, z]. */
    @SuppressWarnings("unchecked")
    public static Object name(Object node) {
        if (node == null) return null;
        if (node instanceof core.game.node.entity.player.Player) return "player";
        if (node instanceof core.game.node.entity.npc.NPC) return "npc#" + npcs.indexOf(node);
        if (node instanceof core.game.node.scenery.Scenery) {
            core.game.node.scenery.Scenery s = (core.game.node.scenery.Scenery) node;
            JSONArray a = loc(s.location());
            a.add(0, s.getId());
            return a;
        }
        if (node instanceof core.game.world.map.Location) return loc((core.game.world.map.Location) node);
        if (node instanceof core.game.node.item.Item) {
            core.game.node.item.Item i = (core.game.node.item.Item) node;
            return list("item", i.getId(), i.getAmount());
        }
        return node.getClass().getSimpleName();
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
    public static boolean holds(String key, int id) {
        JSONArray held = (JSONArray) get(key);
        if (held == null) return false;
        for (Object o : held) if (((Number) o).intValue() == id) return true;
        return false;
    }
    public static int amount(int id) {
        int n = 0;
        for (int[] s : inventory) if (s[0] == id) n += s[1];
        return n;
    }
}
