package oracle;

import java.util.ArrayList;
import java.util.HashMap;
import java.util.List;
import java.util.Map;
import org.json.simple.JSONArray;
import org.json.simple.JSONObject;

/**
 * The recording world of one case: every adapter member records its call here and answers from the case's declared
 * state (service inputs, not ports). "player": location, stage, inventory [[id, amount]], bank [[id, amount]],
 * equipment {slot: id}, full (inventory adds fail), attributes {key: value}, levels {skill: level}, pickaxe [id,
 * animation], run, username, storeBook; "npcs": [[id, x, y, z]]; "local": the NPC indices getLocalNPCs answers;
 * "draws": RandomFunction.random's answers in order (1 once used up); "durations": {animation: ticks} (1 when absent).
 */
public final class W {
    public static JSONObject state;
    public static JSONArray trace;
    public static final List<core.game.node.entity.npc.NPC> npcs = new ArrayList<>();
    public static final Map<String, Object> handlers = new HashMap<>();
    public static final List<core.game.system.task.Pulse> pulses = new ArrayList<>();
    public static final Map<String, Object> kept = new HashMap<>();
    public static final Map<String, Object> attributes = new HashMap<>();
    public static final List<int[]> inventory = new ArrayList<>();
    public static core.game.component.Component component;
    public static core.game.world.map.zone.MapZone zone;
    public static int stage, draw;

    public static void reset(JSONObject s) {
        state = s;
        npcs.clear(); handlers.clear(); pulses.clear(); kept.clear(); attributes.clear(); inventory.clear();
        component = null; zone = null; draw = 0;
        stage = integer("stage", 0);
        JSONObject attrs = (JSONObject) get("attributes");
        if (attrs != null) for (Object k : attrs.keySet()) attributes.put(strip((String) k), value(attrs.get(k)));
        JSONArray inv = (JSONArray) get("inventory");
        if (inv != null) for (Object o : inv) {
            JSONArray a = (JSONArray) o;
            inventory.add(new int[] {((Number) a.get(0)).intValue(), ((Number) a.get(1)).intValue()});
        }
        JSONArray list = (JSONArray) s.get("npcs");
        if (list != null) for (Object o : list) {
            JSONArray a = (JSONArray) o;
            new core.game.node.entity.npc.NPC(((Number) a.get(0)).intValue(),
                new core.game.world.map.Location(((Number) a.get(1)).intValue(), ((Number) a.get(2)).intValue(), ((Number) a.get(3)).intValue()));
        }
    }
    public static Object value(Object v) { return v instanceof Long ? Integer.valueOf(((Long) v).intValue()) : v; }
    public static String strip(String key) { return key.startsWith("/save:") ? key.substring(6) : key; }

    @SuppressWarnings("unchecked")
    public static void emit(String name, Object... args) {
        JSONArray row = new JSONArray();
        row.add(name);
        for (Object a : args) row.add(a instanceof Integer ? Long.valueOf((Integer) a) : a);
        trace.add(row);
    }
    @SuppressWarnings("unchecked")
    public static JSONArray loc(core.game.world.map.Location l) {
        if (l == null) return null;
        return list(l.getX(), l.getY(), l.getZ());
    }
    @SuppressWarnings("unchecked")
    public static JSONArray list(Object... items) {
        JSONArray a = new JSONArray();
        for (Object o : items) a.add(o instanceof Integer ? Long.valueOf((Integer) o) : o);
        return a;
    }
    public static JSONArray strs(String... l) { return list((Object[]) l); }
    public static JSONArray ints(int... l) { JSONArray a = new JSONArray(); for (int i : l) a.add(Long.valueOf(i)); return a; }
    /** A node's name in the trace: "player", "npc#index", an item's ["item", id], a location's [x, y, z]. */
    public static Object name(Object node) {
        if (node == null) return null;
        if (node instanceof core.game.node.entity.player.Player) return "player";
        if (node instanceof core.game.node.entity.npc.NPC) return "npc#" + npcs.indexOf(node);
        if (node instanceof core.game.world.map.Location) return loc((core.game.world.map.Location) node);
        return node.getClass().getSimpleName();
    }
    public static Object get(String key) {
        JSONObject p = (JSONObject) state.get("player");
        return p == null ? null : p.get(key);
    }
    public static boolean flag(String key) { return Boolean.TRUE.equals(get(key)); }
    public static int integer(String key, int fail) { Object v = get(key); return v == null ? fail : ((Number) v).intValue(); }
    public static int duration(int anim) {
        JSONObject d = (JSONObject) state.get("durations");
        Object v = d == null ? null : d.get(String.valueOf(anim));
        return v == null ? 1 : ((Number) v).intValue();
    }
    public static int draw() {
        JSONArray d = (JSONArray) state.get("draws");
        return d == null || draw >= d.size() ? 1 : ((Number) d.get(draw++)).intValue();
    }
    public static int level(int skill) {
        JSONObject l = (JSONObject) get("levels");
        Object v = l == null ? null : l.get(String.valueOf(skill));
        return v == null ? 1 : ((Number) v).intValue();
    }
    public static Integer equipped(int slot) {
        JSONObject e = (JSONObject) get("equipment");
        Object v = e == null ? null : e.get(String.valueOf(slot));
        return v == null ? null : ((Number) v).intValue();
    }
    public static int amount(String container, int id) {
        if (container.equals("inventory")) { int n = 0; for (int[] s : inventory) if (s[0] == id) n += s[1]; return n; }
        JSONArray held = (JSONArray) get(container);
        int n = 0;
        if (held != null) for (Object o : held) { JSONArray a = (JSONArray) o; if (((Number) a.get(0)).intValue() == id) n += ((Number) a.get(1)).intValue(); }
        return n;
    }
    public static boolean add(int id, int amount) {
        if (flag("full")) return false;
        inventory.add(new int[] {id, amount});
        return true;
    }
    public static boolean remove(int id, int amount) {
        if (amount("inventory", id) < amount) return false;
        for (int i = 0; i < inventory.size(); i++) if (inventory.get(i)[0] == id) { inventory.remove(i); return true; }
        return false;
    }
}
