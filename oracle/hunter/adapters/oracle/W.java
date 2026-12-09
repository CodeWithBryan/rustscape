package oracle;

import core.game.node.entity.npc.NPC;
import core.game.node.entity.player.Player;
import core.game.node.item.GroundItem;
import core.game.node.item.Item;
import core.game.node.scenery.Scenery;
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
    /** RandomFunction.RANDOM: each draw is the case's next declared one. */
    public static final class Draws extends java.util.Random {
        @Override public int nextInt(int bound) {
            JSONArray draws = (JSONArray) state.get("draws");
            int v = ((Number) draws.remove(0)).intValue();
            emit("random", bound, v);
            return v;
        }
        @Override public double nextDouble() {
            JSONArray draws = (JSONArray) state.get("doubles");
            double v = ((Number) draws.remove(0)).doubleValue();
            emit("randomDouble", bits(v));
            return v;
        }
    }

    /** A player's spell (properties.spell): its id. */
    public static final class Spell {
        private final int id;
        public Spell(int id) { this.id = id; }
        public int getSpellId() { return id; }
    }
    /** The unseeded Random of Collections.shuffle (WeightedTable.roll's shuffled()): the case's next "sdraws" entry. */
    public static int shuffleDraw(int bound) {
        JSONArray draws = (JSONArray) state.get("sdraws");
        int v = ((Number) draws.remove(0)).intValue();
        emit("shuffle", bound, v);
        return v;
    }
    /** A behaviour's class name (the shared default is "default"). */
    public static String behaviorName(Object b) {
        if (core.game.node.entity.npc.NPCBehavior.isDefault((core.game.node.entity.npc.NPCBehavior) b)) return "default";
        return b.getClass().getSimpleName();
    }
    public static Player player;
    public static final List<NPC> npcs = new ArrayList<>();
    public static final List<Scenery> sceneries = new ArrayList<>();
    public static final List<Scenery> placed = new ArrayList<>();
    public static final List<GroundItem> grounds = new ArrayList<>();
    public static final List<Pulse> world = new ArrayList<>();
    public static final List<Object> hooks = new ArrayList<>();
    public static final java.util.TreeSet<String> registered = new java.util.TreeSet<>();
    public static Pulse pulse;
    /** The plugins ClassScanner.definePlugin was given, in order (no record). */
    public static final List<Object> defined = new ArrayList<>();
    /** The handler ImplingJarListener registered. */
    public static kotlin.jvm.functions.Function2<Player, core.game.node.Node, Boolean> listener;
    /** The handlers listeners registered, by "TYPE|id|option". */
    public static final java.util.HashMap<String, kotlin.jvm.functions.Function2<Player, core.game.node.Node, Boolean>> handlers = new java.util.HashMap<>();
    /** The destination overrides (setDest) listeners registered, by "TYPE|id|option". */
    public static final java.util.HashMap<String, kotlin.jvm.functions.Function2<core.game.node.entity.Entity, core.game.node.Node, Location>> destinations = new java.util.HashMap<>();
    /** The callbacks DialogueLabeller.exec kept, in order. */
    public static final List<kotlin.jvm.functions.Function2<Player, NPC, kotlin.Unit>> execs = new ArrayList<>();
    /** The onUseAnyWith handlers, by "TYPE|with id". */
    public static final java.util.HashMap<String, kotlin.jvm.functions.Function3<Player, core.game.node.Node, core.game.node.Node, Boolean>> useAny = new java.util.HashMap<>();
    /** The interface handlers InterfaceListeners registered (onOpen and on), by component id. */
    public static final java.util.HashMap<Integer, kotlin.jvm.functions.Function2<Player, core.game.component.Component, Boolean>> ifaceOpen = new java.util.HashMap<>();
    public static final java.util.HashMap<Integer, kotlin.jvm.functions.Function6<Player, core.game.component.Component, Integer, Integer, Integer, Integer, Boolean>> ifaceOn = new java.util.HashMap<>();
    private static final java.util.IdentityHashMap<Object, Object> excluded = new java.util.IdentityHashMap<>();
    public static JSONObject state;
    public static JSONArray trace;

    public static void reset(JSONObject s) {
        state = s;
        npcs.clear(); sceneries.clear(); placed.clear(); grounds.clear(); world.clear(); hooks.clear(); registered.clear(); defined.clear(); handlers.clear(); destinations.clear(); ifaceOpen.clear(); ifaceOn.clear(); useAny.clear(); execs.clear(); trackers.clear();
        pulse = null;
        listener = null;
        excluded.clear();
    }
    /** A table excluding() made from another. */
    public static void excludedFrom(Object filtered, Object source) { excluded.put(filtered, source); }
    /** The ImplingLoot constant whose table this is (or the table excluding() made it from). */
    public static String jarOf(Object table) {
        Object t = excluded.getOrDefault(table, table);
        for (content.global.handlers.item.ImplingLoot l : content.global.handlers.item.ImplingLoot.values()) if (l.getTable() == t) return l.name();
        return null;
    }
    /** A table's roll: the case's declared items. */
    public static java.util.ArrayList<Item> loot() {
        java.util.ArrayList<Item> items = new java.util.ArrayList<>();
        for (Object o : (JSONArray) state.get("loot")) {
            JSONArray pair = (JSONArray) o;
            items.add(new Item(((Number) pair.get(0)).intValue(), ((Number) pair.get(1)).intValue()));
        }
        return items;
    }
    @SuppressWarnings("unchecked")
    public static void emit(String name, Object... args) {
        if (trace == null) return;
        JSONArray row = new JSONArray();
        row.add(name);
        for (Object a : args) row.add(a);
        trace.add(row);
    }
    /** A handler a plugin's newInstance registered: the definition kind, key, id and handler class. */
    public static void register(String kind, Object key, int id, String handler) {
        registered.add(kind + "|" + key + "|" + id + "|" + handler.replace("content.global.skill.hunter.", ""));
    }
    public static String label(Object o) {
        if (o == null) return null;
        if (o instanceof Player) return "player";
        if (o instanceof NPC) return "n" + npcs.indexOf(o);
        if (o instanceof Scenery) return "s" + ((Scenery) o).serial;
        return o.getClass().getSimpleName();
    }
    /** The values as a JSON array. */
    @SuppressWarnings("unchecked")
    public static JSONArray array(Object... values) {
        JSONArray a = new JSONArray();
        for (Object v : values) a.add(v);
        return a;
    }
    public static Object json(Object value) {
        // A Long is a System.currentTimeMillis() stamp (the pitfall's timestamps): the wall clock is not recorded.
        if (value instanceof Long) return "long";
        if (value == null || value instanceof Number || value instanceof Boolean || value instanceof String) return value;
        return value.getClass().getSimpleName();
    }
    @SuppressWarnings("unchecked")
    public static JSONArray loc(Location l) {
        if (l == null) return null;
        JSONArray a = new JSONArray();
        a.add(l.getX()); a.add(l.getY()); a.add(l.getZ());
        return a;
    }
    public static Location location(Object o) {
        if (o == null) return null;
        JSONArray a = (JSONArray) o;
        return new Location(((Number) a.get(0)).intValue(), ((Number) a.get(1)).intValue(), ((Number) a.get(2)).intValue());
    }
    public static String bits(double value) { return String.format("d:%016x", Double.doubleToRawLongBits(value)); }
    public static boolean flag(String key) { return Boolean.TRUE.equals(state.get(key)); }
    public static int number(String key) { return ((Number) state.get(key)).intValue(); }
    public static int level(int skill) {
        Object v = ((JSONObject) state.get("levels")).get(Integer.toString(skill));
        return v == null ? 1 : ((Number) v).intValue();
    }
    public static int held(int id) {
        Object v = ((JSONObject) state.get("inv")).get(Integer.toString(id));
        return v == null ? 0 : ((Number) v).intValue();
    }
    @SuppressWarnings("unchecked")
    public static boolean remove(Item item) {
        boolean ok = held(item.getId()) >= item.getAmount();
        emit("remove", item.getId(), item.getAmount(), ok);
        if (ok) {
            int left = held(item.getId()) - item.getAmount();
            JSONObject inv = (JSONObject) state.get("inv");
            if (left == 0) inv.remove(Integer.toString(item.getId())); else inv.put(Integer.toString(item.getId()), (long) left);
        }
        return ok;
    }
    @SuppressWarnings("unchecked")
    public static void add(Item item) {
        emit("add", item.getId(), item.getAmount());
        ((JSONObject) state.get("inv")).put(Integer.toString(item.getId()), (long) (held(item.getId()) + item.getAmount()));
    }
    /** The case's bank: "bankFull" refuses an add; "bankKeeps" refuses a removal. */
    @SuppressWarnings("unchecked")
    public static boolean bankAdd(int id, int amount) {
        boolean ok = !flag("bankFull");
        emit("bankAdd", id, amount, ok);
        return ok;
    }
    public static boolean bankRemove(int id, int amount) {
        boolean ok = !flag("bankKeeps");
        emit("bankRemove", id, amount, ok);
        return ok;
    }
    /** The case's inventory slots ("invSlots": slot -> [id, amount]); null for an empty slot. */
    public static Item invSlot(int slot) {
        JSONObject slots = (JSONObject) state.get("invSlots");
        Object v = slots == null ? null : slots.get(Integer.toString(slot));
        emit("invSlot", slot);
        if (v == null) return null;
        JSONArray a = (JSONArray) v;
        return new Item(((Number) a.get(0)).intValue(), ((Number) a.get(1)).intValue());
    }
    public static boolean equipped(int id) {
        for (Object o : (JSONArray) state.get("equipment")) if (((Number) o).intValue() == id) return true;
        return false;
    }
    /** A declared equipment slot's id (the case's "slots"), or null. */
    public static Object slot(int slot) {
        JSONObject slots = (JSONObject) state.get("slots");
        return slots == null ? null : slots.get(Integer.toString(slot));
    }
    @SuppressWarnings("unchecked")
    public static boolean unequip(int id) {
        boolean ok = equipped(id);
        emit("unequip", id, ok);
        if (ok) {
            ((JSONArray) state.get("equipment")).removeIf(o -> ((Number) o).intValue() == id);
            Object weapon = state.get("weapon");
            if (weapon != null && ((Number) weapon).intValue() == id) state.remove("weapon");
        }
        return ok;
    }
    @SuppressWarnings("unchecked")
    public static boolean equip(int id, boolean fire, boolean fromInventory) {
        boolean ok = !flag("equipRefused");
        emit("equip", id, fire, fromInventory, ok);
        if (ok) {
            ((JSONArray) state.get("equipment")).add((long) id);
            JSONArray weapons = (JSONArray) state.get("weaponItems");
            if (weapons != null) for (Object o : weapons) if (((Number) o).intValue() == id) state.put("weapon", (long) id);
        }
        return ok;
    }
    /** ContentAPI removeAll: every unit of the id from the inventory or the equipment. */
    @SuppressWarnings("unchecked")
    public static boolean removeAll(int id, String container) {
        boolean ok;
        if (container.equals("EQUIPMENT")) {
            ok = equipped(id);
            if (ok) {
                ((JSONArray) state.get("equipment")).removeIf(o -> ((Number) o).intValue() == id);
                Object weapon = state.get("weapon");
                if (weapon != null && ((Number) weapon).intValue() == id) state.remove("weapon");
            }
        } else {
            ok = held(id) > 0;
            ((JSONObject) state.get("inv")).remove(Integer.toString(id));
        }
        emit("removeAll", id, container, ok);
        return ok;
    }
    /** RandomFunction.getRandom(max): Math.random() is unseeded; the case's next "mdraws" entry answers it. */
    public static int mathRandom(int max) {
        JSONArray draws = (JSONArray) state.get("mdraws");
        int v = ((Number) draws.remove(0)).intValue();
        emit("mathRandom", max, v);
        return v;
    }
    /** Kotlin's Collection.random() in the tracking classes: the case's next "kdraws" entry. */
    public static int kotlinRandom(int size) {
        JSONArray draws = (JSONArray) state.get("kdraws");
        int v = ((Number) draws.remove(0)).intValue();
        emit("kotlinRandom", size, v);
        return v;
    }
    public static int duration(int id) { return ((Number) ((JSONObject) state.get("durations")).get(Integer.toString(id))).intValue(); }
    public static String name(String table, int id) {
        Object v = ((JSONObject) state.get(table)).get(Integer.toString(id));
        return v == null ? "null" : (String) v;
    }
    /** The tracking plugins a case defined, by kind ("common", "polar"). */
    public static final java.util.HashMap<String, Object> trackers = new java.util.HashMap<>();
    public static Location playerLocation() { return location(state.get("loc")); }
    private static JSONObject npc(Object entity) { return (JSONObject) ((JSONArray) state.get("npcs")).get(npcs.indexOf(entity)); }
    public static Location spawn(Object entity) {
        if (entity instanceof Player) return playerLocation();
        return location(npc(entity).get("spawn"));
    }
    public static boolean npcFlag(Object entity, String key) { return Boolean.TRUE.equals(npc(entity).get(key)); }
    public static Location npcLocation(Object entity, String key) { return location(npc(entity).get(key)); }
    public static int nextScenery(Scenery s) { sceneries.add(s); return sceneries.size() - 1; }
    public static int nextGround(GroundItem g) { grounds.add(g); return grounds.size() - 1; }
    public static void place(Scenery s) {
        placed.removeIf(o -> o.getLocation().equals(s.getLocation()) && o.getType() == s.getType());
        placed.add(s);
    }
    public static boolean unplace(Scenery s) { return placed.remove(s); }
    public static boolean placed(Scenery s) { return placed.contains(s); }
    public static Scenery objectAt(Location l) {
        for (Scenery s : placed) if (s.getLocation().equals(l)) return s;
        return null;
    }
}
