package oracle;

import core.game.event.EventHook;
import java.util.HashMap;
import java.util.Map;
import org.json.simple.JSONArray;
import org.json.simple.JSONObject;

/**
 * The recording world of one case. Answers come from the case's declared
 * state; they are service inputs, not ports of the original subsystems.
 */
public final class W {
    /**
     * RandomFunction.RANDOM: each draw is the case's next declared one,
     * reduced modulo the bound (floorMod), so a declared list fits any bound.
     */
    public static final class Draws extends java.util.Random {
        @Override public int nextInt(int bound) {
            JSONArray draws = (JSONArray) state.get("draws");
            int v = Math.floorMod(((Number) draws.remove(0)).intValue(), bound);
            emit("random", bound, v);
            return v;
        }
    }

    public static JSONObject state;
    /** ComponentDefinition plugins (setPlugin), by component id. */
    public static final Map<Integer, core.game.component.ComponentPlugin> componentPlugins = new HashMap<>();
    /** The definitions' handlers (Handlers.put), by "kind:id:key". */
    public static final Map<String, Object> handlers = new HashMap<>();
    /** The plugins ClassScanner.definePlugin ran, in order. */
    public static final java.util.List<Object> plugins = new java.util.ArrayList<>();
    /** InterfaceManager's opened component. */
    public static core.game.component.Component opened;
    @SuppressWarnings("unchecked")
    public static JSONArray intList(int[] values) {
        JSONArray all = new JSONArray();
        for (int v : values) all.add(v);
        return all;
    }
    public static JSONArray trace;
    /** The player's attributes ("slayer-manager"). */
    public static final Map<String, Object> attributes = new HashMap<>();
    /** The hook the player was last given. */
    @SuppressWarnings("rawtypes")
    public static EventHook hook;
    /** The use-with handler an InteractionListener last registered. */
    public static kotlin.jvm.functions.Function3<core.game.node.entity.player.Player, core.game.node.Node, core.game.node.Node, Boolean> useWith;

    @SuppressWarnings("unchecked")
    public static void emit(String name, Object... args) {
        JSONArray row = new JSONArray();
        row.add(name);
        for (Object a : args) row.add(a);
        trace.add(row);
    }
    public static String bits(double value) { return String.format("d:%016x", Double.doubleToRawLongBits(value)); }
    public static int number(String key) { return ((Number) state.get(key)).intValue(); }
    /** A declared level (state "levels", by skill), 1 when not declared. */
    public static int level(int skill) {
        Object v = ((JSONObject) state.get("levels")).get(Integer.toString(skill));
        return v == null ? 1 : ((Number) v).intValue();
    }
    public static boolean equipped(int id) { return ((JSONArray) state.get("equipment")).contains((long) id); }
    public static boolean questMet(String quest) { return ((JSONArray) state.get("quests")).contains(quest); }
    /** The declared name, the one declared for every id ("*"), or null. */
    public static String npcName(int id) {
        JSONObject names = (JSONObject) state.get("npcNames");
        Object name = names.containsKey(Integer.toString(id)) ? names.get(Integer.toString(id)) : names.get("*");
        return (String) name;
    }
}
