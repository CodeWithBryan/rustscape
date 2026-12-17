package oracle;

import core.game.interaction.OptionHandler;
import core.game.node.entity.npc.NPC;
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
    /** What the last registration made: [id, key] rows and ["npc", id] rows. */
    public static JSONArray registrations = new JSONArray();
    public static OptionHandler handler;
    /** The case's NPCs, in creation order, and the pulses submitted to the world pulser. */
    public static final List<NPC> npcs = new ArrayList<>();
    public static final List<Pulse> pulses = new ArrayList<>();
    /** ComponentDefinition.put's plugins by component id. */
    public static final java.util.Map<Integer, core.game.component.ComponentPlugin> components = new java.util.HashMap<>();
    /** An attribute value as the trace shows it: a node as [id, tile, rotation]. */
    @SuppressWarnings("unchecked")
    public static Object value(Object v) {
        if (!(v instanceof core.game.node.scenery.Scenery)) return v;
        core.game.node.scenery.Scenery s = (core.game.node.scenery.Scenery) v;
        JSONArray out = new JSONArray();
        out.add(s.getId()); out.add(tile(s.getLocation())); out.add(s.getRotation());
        return out;
    }
    /** InteractionListener.on's handlers, in registration order. */
    public static final List<kotlin.jvm.functions.Function2<core.game.node.entity.player.Player, core.game.node.Node, Boolean>> listeners = new ArrayList<>();
    @SuppressWarnings("unchecked")
    public static void listen(int id, String type, String[] options, kotlin.jvm.functions.Function2<core.game.node.entity.player.Player, core.game.node.Node, Boolean> handler) {
        JSONArray row = new JSONArray();
        row.add("on"); row.add(id); row.add(type); row.add(lines(options)); row.add(listeners.size());
        registrations.add(row);
        listeners.add(handler);
    }
    /** The plugins ClassScanner.definePlugin defined (RugMerchantDialogue's RugMerchantPlugin). */
    public static final List<Object> defined = new ArrayList<>();
    /** registerLogoutListener's handlers by key. */
    public static final java.util.Map<String, kotlin.jvm.functions.Function1<core.game.node.entity.player.Player, kotlin.Unit>> logoutListeners = new java.util.HashMap<>();
    /** The declared game tick (0 when the case names none). */
    public static int ticks() {
        Object v = state.get("ticks");
        return v == null ? 0 : ((Number) v).intValue();
    }
    /** The declared equipment (slot to id). */
    public static Integer equipped(int slot) {
        JSONObject e = (JSONObject) state.get("equipment");
        Object v = e == null ? null : e.get(String.valueOf(slot));
        return v == null ? null : ((Number) v).intValue();
    }
    @SuppressWarnings("unchecked")
    public static void equip(int slot, Integer id) {
        JSONObject e = (JSONObject) state.get("equipment");
        if (e == null) { e = new JSONObject(); state.put("equipment", e); }
        if (id == null) e.remove(String.valueOf(slot)); else e.put(String.valueOf(slot), (long) id);
    }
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
    public static void registerNpc(int id) {
        JSONArray row = new JSONArray();
        row.add("npc"); row.add(id);
        registrations.add(row);
    }
    @SuppressWarnings("unchecked")
    public static void registerNpcOption(int id, String key) {
        JSONArray row = new JSONArray();
        row.add("npcOption"); row.add(id); row.add(key);
        registrations.add(row);
    }
    /** The declared inventory amount of an item (0 when the case names none). */
    public static int amount(int id) {
        JSONObject items = (JSONObject) state.get("items");
        Object v = items == null ? null : items.get(String.valueOf(id));
        return v == null ? 0 : ((Number) v).intValue();
    }
    @SuppressWarnings("unchecked")
    public static void setAmount(int id, int amount) {
        JSONObject items = (JSONObject) state.get("items");
        if (items == null) { items = new JSONObject(); state.put("items", items); }
        if (amount == 0) items.remove(String.valueOf(id)); else items.put(String.valueOf(id), (long) amount);
    }
    public static boolean flag(String key) { return Boolean.TRUE.equals(state.get(key)); }
    /** The declared per-NPC flag (a list by creation index; false past its end). */
    public static boolean npcFlag(String key, int index) {
        JSONArray flags = (JSONArray) state.get(key);
        return flags != null && index < flags.size() && Boolean.TRUE.equals(flags.get(index));
    }
    /** The declared static level of a skill (1 when the case names none). */
    public static int level(int skill) {
        JSONObject levels = (JSONObject) state.get("levels");
        Object v = levels == null ? null : levels.get(String.valueOf(skill));
        return v == null ? 1 : ((Number) v).intValue();
    }
    public static Location player() {
        JSONArray at = (JSONArray) state.get("player");
        return Location.create(((Number) at.get(0)).intValue(), ((Number) at.get(1)).intValue(), ((Number) at.get(2)).intValue());
    }
    public static Object attribute(String key) { return ((JSONObject) state.get("attributes")).get(key); }
    @SuppressWarnings("unchecked")
    public static void setAttribute(String key, Object value) {
        JSONObject attributes = (JSONObject) state.get("attributes");
        if (value == null) attributes.remove(key); else attributes.put(key, value);
    }
    private static String key(Location l) { return l.getX() + "," + l.getY() + "," + l.getZ(); }
    public static Integer object(Location l) {
        Object id = ((JSONObject) state.get("objects")).get(key(l));
        return id == null ? null : ((Number) id).intValue();
    }
    @SuppressWarnings("unchecked")
    public static void put(Location l, Integer id) {
        JSONObject objects = (JSONObject) state.get("objects");
        if (id == null) objects.remove(key(l)); else objects.put(key(l), (long) id);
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
