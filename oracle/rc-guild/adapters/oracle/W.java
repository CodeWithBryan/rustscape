package oracle;

import core.game.node.Node;
import core.game.node.entity.Entity;
import core.game.world.map.Location;
import java.util.HashMap;
import java.util.Map;
import org.json.simple.JSONArray;
import org.json.simple.JSONObject;

/** The recording world: the declared case state, the trace and the objects the driver calls back. */
public final class W {
    public static JSONObject state;
    public static JSONArray trace = new JSONArray();
    public static JSONArray registrations = new JSONArray();
    public static int npcs;
    public static Object input;
    public static final Map<String, Object> handlers = new HashMap<>();
    public static final Map<Integer, Object> ifaceOn = new HashMap<>();
    public static final Map<Integer, Object> ifaceOpen = new HashMap<>();
    public static final Map<Integer, Object> ifaceClose = new HashMap<>();

    @SuppressWarnings("unchecked")
    public static void emit(Object... args) {
        JSONArray a = new JSONArray();
        for (Object o : args) a.add(o);
        trace.add(a);
    }

    @SuppressWarnings("unchecked")
    public static void register(Object... args) {
        JSONArray a = new JSONArray();
        for (Object o : args) a.add(o);
        registrations.add(a);
    }

    public static String label(Entity e) {
        return e == null ? null : e.name;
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

    public static JSONObject player(String name) {
        return (JSONObject) ((JSONObject) state.get("players")).get(name);
    }

    public static JSONObject map(JSONObject p, String key) {
        Object o = p.get(key);
        return o == null ? new JSONObject() : (JSONObject) o;
    }

    public static int level(String name, String kind, int skill) {
        Object o = map(player(name), kind).get(Integer.toString(skill));
        return o == null ? 1 : num(o);
    }

    /** A node as the trace names it: a player's name, an item's or scenery's kind and id. */
    @SuppressWarnings("unchecked")
    public static Object nodeLabel(Node n) {
        if (n instanceof Entity) return ((Entity) n).name;
        JSONArray a = new JSONArray();
        a.add(n instanceof core.game.node.scenery.Scenery ? "scenery" : n instanceof core.game.node.item.Item ? "item" : "node");
        a.add(n.getId());
        return a;
    }

    @SuppressWarnings("unchecked")
    public static <T> T attr(String name, String key, T def) {
        JSONObject attrs = map(player(name), "attrs");
        Object v = attrs.containsKey(key) ? attrs.get(key) : def;
        emit("getAttribute", name, key, v);
        if (v instanceof Long) v = ((Long) v).intValue();
        return (T) v;
    }

    @SuppressWarnings("unchecked")
    public static void setAttr(String name, String key, Object value) {
        JSONObject p = player(name);
        JSONObject attrs = map(p, "attrs");
        attrs.put(key, value);
        p.put("attrs", attrs);
        emit("setAttribute", name, key, value);
    }

    @SuppressWarnings("unchecked")
    public static void removeAttr(String name, String key) {
        JSONObject p = player(name);
        JSONObject attrs = map(p, "attrs");
        attrs.remove(key);
        p.put("attrs", attrs);
        emit("removeAttribute", name, key);
    }

    /** The declared container's slot replaced (INVENTORY: "inv", EQUIPMENT: "equip"); the previous item back. */
    @SuppressWarnings("unchecked")
    public static core.game.node.item.Item replaceSlot(String name, String container, int slot, core.game.node.item.Item item) {
        String key = container.equals("EQUIPMENT") ? "equip" : "inv";
        int size = container.equals("EQUIPMENT") ? 14 : 28;
        JSONObject p = player(name);
        JSONArray slots = (JSONArray) p.get(key);
        if (slots == null) {
            slots = new JSONArray();
            p.put(key, slots);
        }
        while (slots.size() < size) slots.add(null);
        JSONArray old = (JSONArray) slots.get(slot);
        if (item == null) slots.set(slot, null);
        else {
            JSONArray a = new JSONArray();
            a.add(item.getId());
            a.add(item.getAmount());
            slots.set(slot, a);
        }
        return old == null ? null : new core.game.node.item.Item(num(old.get(0)), num(old.get(1)));
    }

    public static String examine(int id) {
        Object o = map(state, "examines").get(Integer.toString(id));
        if (o == null) throw new IllegalStateException("no declared examine for " + id);
        return (String) o;
    }

    private W() {}
}
