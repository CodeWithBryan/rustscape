package oracle;

import core.game.system.task.Pulse;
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

    /** Math.random(): the case's next declared draw, recorded apart from RANDOM. */
    public static double mathRandom() {
        double v = ((Number) list("mathRandom").remove(0)).doubleValue();
        emit("mathRandom", bits(v));
        return v;
    }

    public static JSONObject state;
    public static JSONArray trace;
    /** The pulses submitted to the world's pulser or a pulse manager, in order. */
    public static final List<Pulse> pulses = new ArrayList<>();
    /** The listener handlers, by key ("on:TYPE:id:option", "use:TYPE:used:with", "equip:id", "unequip:id"). */
    public static final java.util.Map<String, Object> handlers = new java.util.HashMap<>();
    /** The scripts queueScript was given, in order. */
    public static final List<kotlin.jvm.functions.Function1<Integer, Boolean>> scripts = new ArrayList<>();
    /** The dialogue actions addDialogueAction was given, in order. */
    public static final List<core.game.dialogue.DialogueAction> actions = new ArrayList<>();

    @SuppressWarnings("unchecked")
    public static void emit(String name, Object... args) {
        JSONArray row = new JSONArray();
        row.add(name);
        for (Object a : args) row.add(a);
        trace.add(row);
    }
    public static String bits(double value) { return String.format("d:%016x", Double.doubleToRawLongBits(value)); }
    public static boolean flag(String key) { return Boolean.TRUE.equals(state.get(key)); }
    public static int number(String key) { return ((Number) state.get(key)).intValue(); }
    public static JSONObject map(String key) { return (JSONObject) state.get(key); }
    public static JSONArray list(String key) { return (JSONArray) state.get(key); }
    /** An item's declared name, or the one the case declares for every item ("*"); otherwise "Item" and its id. */
    public static String itemName(int id) {
        JSONObject names = map("names");
        Object name = names == null ? null : names.get(Integer.toString(id));
        if (name == null && names != null) name = names.get("*");
        return name == null ? "Item " + id : (String) name;
    }
    @SuppressWarnings("unchecked")
    public static JSONArray loc(int x, int y, int z) {
        JSONArray a = new JSONArray();
        a.add(x); a.add(y); a.add(z);
        return a;
    }
}
