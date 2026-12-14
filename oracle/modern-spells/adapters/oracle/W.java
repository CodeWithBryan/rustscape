package oracle;

import org.json.simple.JSONArray;
import org.json.simple.JSONObject;

/**
 * The recording world of one case. Answers come from the case's declared
 * state; they are service inputs, not ports of the original subsystems.
 */
public final class W {
    public static JSONObject state;
    public static JSONArray trace;
    /** The movement pulse SpellListeners.run last gave the pulse manager. */
    public static core.game.interaction.MovementPulse movement;
    /** The pulse the content last ran on the pulse manager or submitted to the world's pulser. */
    public static core.game.system.task.Pulse pulse;
    /** The component plugin ComponentDefinition.put last registered. */
    public static core.game.component.ComponentPlugin component;
    /** The inventory items handed out (a slot's node, toArray), by slot: the container's own objects. */
    public static java.util.Map<Integer, core.game.node.item.Item> slots = new java.util.HashMap<>();
    /** The timer the content last registered. */
    public static core.game.system.timer.RSTimer timer;
    /** The script the content last queued. */
    public static kotlin.jvm.functions.Function1<Integer, Boolean> script;
    /** The skill dialogue's create callback and its max amount callback. */
    public static kotlin.jvm.functions.Function2<Integer, Integer, kotlin.Unit> create;
    public static kotlin.jvm.functions.Function1<Integer, Integer> maxAmount;
    /** The interaction handler an InteractionListener registered for an id array, and that registration. */
    public static kotlin.jvm.functions.Function2<core.game.node.entity.player.Player, core.game.node.Node, Boolean> interaction;
    public static JSONArray registration;
    /** Every single-id registration's handler, by id (SpellTablets registers two), and all registrations in order. */
    public static java.util.Map<Integer, kotlin.jvm.functions.Function2<core.game.node.entity.player.Player, core.game.node.Node, Boolean>> interactions = new java.util.HashMap<>();
    public static JSONArray registrations = new JSONArray();
    /** The destination handler MTAListeners' setDest registered. */
    public static kotlin.jvm.functions.Function2<core.game.node.entity.Entity, core.game.node.Node, core.game.world.map.Location> destination;
    /** NPCContactInterface's listeners: onOpen, onClose and on (the component's buttons), and their registrations. */
    public static kotlin.jvm.functions.Function2<core.game.node.entity.player.Player, core.game.component.Component, Boolean> ifaceOpen, ifaceClose;
    public static kotlin.jvm.functions.Function6<core.game.node.entity.player.Player, core.game.component.Component, Integer, Integer, Integer, Integer, Boolean> ifaceButton;
    public static JSONArray ifaceRegistrations = new JSONArray();
    /** The SpellbookSwapDialogue instance of a case. */
    public static core.game.dialogue.DialoguePlugin dialogue;
    @SuppressWarnings("unchecked")
    public static void ifaceRegistered(String kind, int id) { JSONArray r = new JSONArray(); r.add(kind); r.add(id); ifaceRegistrations.add(r); }
    @SuppressWarnings("unchecked")
    public static void registered(java.util.List<Integer> ids, String type, java.util.List<String> options) {
        registration = new JSONArray();
        JSONArray i = new JSONArray(); i.addAll(ids);
        JSONArray o = new JSONArray(); o.addAll(options);
        registration.add(i); registration.add(type); registration.add(o);
        registrations.add(registration);
    }

    @SuppressWarnings("unchecked")
    public static void emit(String name, Object... args) {
        JSONArray row = new JSONArray();
        row.add(name);
        for (Object a : args) row.add(a);
        trace.add(row);
    }
    /** The other players of a case (lunar targets and local players), by id: one object each. */
    public static java.util.Map<Integer, core.game.node.entity.player.Player> others = new java.util.HashMap<>();
    /** The lambdas the content stored as attribute values, by key. */
    public static java.util.Map<String, Object> lambdas = new java.util.HashMap<>();
    public static core.game.node.entity.player.Player other(int id) {
        return others.computeIfAbsent(id, i -> new core.game.node.entity.player.Player(i));
    }
    /** Whether a node is the case's caster (or not a player: an NPC records as the caster's world does). */
    public static boolean caster(Object entity) {
        return !(entity instanceof core.game.node.entity.player.Player) || entity == Oracle.player()
                || ((core.game.node.entity.player.Player) entity).getId() == 0;
    }
    /** A call on an entity: the caster's rows as before, another player's prefixed with "other" and its id. */
    @SuppressWarnings("unchecked")
    public static void emitAs(Object entity, String name, Object... args) {
        if (caster(entity)) { emit(name, args); return; }
        JSONArray row = new JSONArray();
        row.add("other");
        row.add(((core.game.node.Node) entity).getId());
        row.add(name);
        for (Object a : args) row.add(a);
        trace.add(row);
    }
    /** The state an entity's answers come from: the case's root for the caster, its "players" entry for another. */
    public static JSONObject stateOf(Object entity) {
        if (caster(entity)) return state;
        return (JSONObject) object("players").get(Integer.toString(((core.game.node.Node) entity).getId()));
    }
    public static boolean flagOf(Object entity, String key) { return Boolean.TRUE.equals(stateOf(entity).get(key)); }
    public static int numberOf(Object entity, String key) { return ((Number) stateOf(entity).get(key)).intValue(); }
    public static String bits(double value) { return String.format("d:%016x", Double.doubleToRawLongBits(value)); }
    public static boolean flag(String key) { return Boolean.TRUE.equals(state.get(key)); }
    public static int number(String key) { return ((Number) state.get(key)).intValue(); }
    public static JSONObject object(String key) { return (JSONObject) state.get(key); }
    public static JSONArray array(String key) { return (JSONArray) state.get(key); }
    public static boolean listed(String key, String value) { return array(key).contains(value); }

    /** An item's declared name, or the one the case declares for every item ("*"); otherwise "Item" and its id. */
    public static String itemName(int id) {
        Object name = object("names").get(Integer.toString(id));
        if (name == null) name = object("names").get("*");
        return name == null ? "Item " + id : (String) name;
    }
    /** An item definition's declared field. */
    public static Object def(int id, String field) {
        JSONObject d = (JSONObject) object("defs").get(Integer.toString(id));
        return d == null ? null : d.get(field);
    }

    // ---- the inventory: a list of 28 slots, each null or [id, amount].
    public static JSONArray slot(int i) { return (JSONArray) array("inv").get(i); }
    public static int amountOf(int id) {
        int total = 0;
        for (Object o : array("inv")) {
            if (o == null) continue;
            JSONArray s = (JSONArray) o;
            if (((Number) s.get(0)).intValue() == id) total += ((Number) s.get(1)).intValue();
        }
        return total;
    }
    /** Removes up to the amount from the first slots holding the id; false (and nothing removed) when short. */
    @SuppressWarnings("unchecked")
    public static boolean take(int id, int amount) {
        if (amount <= 0 || amountOf(id) < amount) return false;
        JSONArray inv = array("inv");
        for (int i = 0; i < inv.size() && amount > 0; i++) {
            JSONArray s = (JSONArray) inv.get(i);
            if (s == null || ((Number) s.get(0)).intValue() != id) continue;
            int have = ((Number) s.get(1)).intValue();
            int used = Math.min(have, amount);
            amount -= used;
            if (have - used == 0) inv.set(i, null);
            else s.set(1, have - used);
        }
        return true;
    }
    /** Adds to the slot holding the id, else to the first empty slot; false when full. */
    @SuppressWarnings("unchecked")
    public static boolean put(int id, int amount) {
        JSONArray inv = array("inv");
        for (Object o : inv) {
            JSONArray s = (JSONArray) o;
            if (s != null && ((Number) s.get(0)).intValue() == id) {
                s.set(1, ((Number) s.get(1)).intValue() + amount);
                return true;
            }
        }
        for (int i = 0; i < inv.size(); i++) {
            if (inv.get(i) == null) {
                JSONArray s = new JSONArray();
                s.add(id); s.add(amount);
                inv.set(i, s);
                return true;
            }
        }
        return false;
    }
}
