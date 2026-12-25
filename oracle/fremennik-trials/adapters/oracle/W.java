package oracle;

import java.util.ArrayList;
import java.util.HashMap;
import java.util.List;
import java.util.Map;
import org.json.simple.JSONArray;
import org.json.simple.JSONObject;

/**
 * The recording world of one case: every adapter member records its call here and answers from the case's declared
 * state (service inputs, not ports). "player": location, stage, complete, questPoints, mastered (skill names),
 * varrockTask (the Varrock diary task 1, 1), levels {skill: static level}, lifepoints, prayer, teleBlocked, username,
 * male, inactive, inventory [[id, amount]], equipment [[id, amount]], addFails (ids), attributes {key: value};
 * "defs": {id: [name, equipment slot, weapon interface]} (the item definitions hasEquippableItems reads);
 * "scenery": [[id, x, y, z]] the scenery getScenery answers; "region": [[id, x, y, z]] the region's objects;
 * "npcs": [[id, x, y, z]] the NPCs the world holds (npc#0.. before any the content makes); "local": [npc indices]
 * getLocalNPCs answers; "find": {id: npc index} Repository.findNPC answers; "bankFree": the bank's free slots.
 */
public final class W {
    public static JSONObject state;
    public static JSONArray trace;
    /** The NPCs, in order (their index is their name in the trace). */
    public static final List<core.game.node.entity.npc.NPC> npcs = new ArrayList<>();
    /** The registered handlers by key ("on:<id>:<option>", "use:<used>:<with>"). */
    public static final Map<String, Object> handlers = new HashMap<>();
    /** InteractionListeners' own keys ("<id>:<type>:<option>", "<used>:<with>:<type>") with the handler's label:
     * its duplicate checks, which throw as the original's do (ClassScanner then logs the class and goes on). */
    public static final Map<String, String> registered = new HashMap<>();
    /** The interface listener's handlers ("open", "close", "button"). */
    public static final Map<String, Object> iface = new HashMap<>();
    /** The submitted pulses, in order. */
    public static final List<core.game.system.task.Pulse> pulses = new ArrayList<>();
    /** The queued scripts, in order. */
    public static final List<kotlin.jvm.functions.Function1<Integer, Boolean>> scripts = new ArrayList<>();
    /** The dialogue file the interpreter opened last. */
    public static Object file;
    /** The dialogue action addAction kept last. */
    public static Object action;
    /** The player's attributes (the "/save:" prefix stripped, as GameAttributes does). */
    public static final Map<String, Object> attributes = new HashMap<>();
    /** Each NPC's attributes. */
    public static final Map<Object, Map<String, Object>> npcAttributes = new HashMap<>();
    /** The player's extensions by class. */
    public static final Map<Class<?>, Object> extensions = new HashMap<>();
    public static final List<int[]> inventory = new ArrayList<>();
    public static final List<int[]> equipment = new ArrayList<>();
    public static core.game.world.map.Location location;
    public static int lifepoints;
    public static double prayer;
    /** The case's Kotlin Random.Default draws ("kdraws"), in order. */
    private static int draws;

    /** The next Kotlin Random.Default draw (0 once the case's are used up). */
    public static int draw() {
        JSONArray k = worldList("kdraws");
        return draws < k.size() ? ((Number) k.get(draws++)).intValue() : 0;
    }

    @SuppressWarnings("unchecked")
    public static void reset(JSONObject s) {
        state = s;
        draws = 0;
        npcs.clear();
        handlers.clear();
        registered.clear();
        iface.clear();
        pulses.clear();
        scripts.clear();
        file = null;
        action = null;
        attributes.clear();
        npcAttributes.clear();
        extensions.clear();
        inventory.clear();
        equipment.clear();
        JSONObject attrs = (JSONObject) get("attributes");
        if (attrs != null) for (Object k : attrs.keySet()) attributes.put(strip((String) k), value(attrs.get(k)));
        stacks("inventory", inventory);
        stacks("equipment", equipment);
        JSONArray at = (JSONArray) get("location");
        location = at == null ? new core.game.world.map.Location(2660, 3660, 0)
            : new core.game.world.map.Location(n(at, 0), n(at, 1), n(at, 2));
        lifepoints = integer("lifepoints", 10);
        Object p = get("prayer");
        prayer = p == null ? 1.0 : ((Number) p).doubleValue();
    }

    private static void stacks(String key, List<int[]> into) {
        JSONArray held = (JSONArray) get(key);
        if (held != null) for (Object o : held) {
            JSONArray a = (JSONArray) o;
            into.add(new int[] {n(a, 0), n(a, 1)});
        }
    }

    public static int n(JSONArray a, int k) { return ((Number) a.get(k)).intValue(); }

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
    public static boolean listed(String key, int id) {
        JSONArray held = (JSONArray) get(key);
        if (held == null) return false;
        for (Object o : held) if (((Number) o).intValue() == id) return true;
        return false;
    }
    public static int amount(List<int[]> c, int id) {
        int n = 0;
        for (int[] s : c) if (s[0] == id) n += s[1];
        return n;
    }
    /** Removes amount of id from the container when it holds that many (Container.remove). */
    public static boolean take(List<int[]> c, int id, int amount) {
        if (amount(c, id) < amount) return false;
        int left = amount;
        for (int k = 0; k < c.size() && left > 0; k++) {
            int[] s = c.get(k);
            if (s[0] != id) continue;
            int t = Math.min(s[1], left);
            s[1] -= t;
            left -= t;
            if (s[1] == 0) c.remove(k--);
        }
        return true;
    }
    /** Adds to the inventory unless the case's addFails names the id. */
    public static boolean give(int id, int amount) {
        if (listed("addFails", id)) return false;
        inventory.add(new int[] {id, amount});
        return true;
    }
    public static JSONArray worldList(String key) {
        Object v = state.get(key);
        return v == null ? new JSONArray() : (JSONArray) v;
    }
    /** The item definition fields of id: [name, equipment slot, weapon interface]. */
    public static JSONArray def(int id) {
        JSONObject defs = (JSONObject) state.get("defs");
        Object d = defs == null ? null : defs.get(Integer.toString(id));
        return d == null ? list("null", -1L, -1L) : (JSONArray) d;
    }
}
