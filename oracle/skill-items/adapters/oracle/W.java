package oracle;

import core.game.dialogue.SkillDialogueHandler;
import core.game.node.Node;
import core.game.node.entity.player.Player;
import core.game.system.task.Pulse;
import java.util.ArrayList;
import java.util.List;
import kotlin.jvm.functions.Function3;
import org.json.simple.JSONArray;
import org.json.simple.JSONObject;

/**
 * The recording world of one case. Answers come from the case's declared
 * state; they are service inputs, not ports of the original subsystems.
 */
public final class W {
    public static final class Registration {
        public String type; public int[] used, with;
        public Function3<Player, Node, Node, Boolean> use;
    }
    public static final List<Registration> registrations = new ArrayList<>();
    public static JSONObject state;
    public static JSONArray trace;
    /** The skill dialogue the case opened last, and the pulse it submitted last. */
    public static SkillDialogueHandler handler;
    public static Pulse pulse;

    public static void registerUse(String type, int[] used, int[] with, Function3<Player, Node, Node, Boolean> use) {
        Registration r = new Registration();
        r.type = type; r.used = used; r.with = with; r.use = use;
        registrations.add(r);
    }
    @SuppressWarnings("unchecked")
    public static void open(SkillDialogueHandler opened, String type, List<Integer> items) {
        handler = opened;
        JSONArray ids = new JSONArray();
        ids.addAll(items);
        emit("open", type, ids);
    }
    /** submitIndividualPulse / pulseManager.run: recorded with the pulse's class, kept for the driver. */
    public static void run(Pulse run) {
        emit("pulse", run.getClass().getSimpleName().isEmpty() ? "anonymous" : run.getClass().getSimpleName(), run.getDelay());
        pulse = run;
    }
    /** The case's item names (`names`: id -> name). */
    public static String name(int id) {
        Object names = state.get("names");
        Object v = names == null ? null : ((JSONObject) names).get(Integer.toString(id));
        return v == null ? null : (String) v;
    }

    @SuppressWarnings("unchecked")
    public static void emit(String name, Object... args) {
        JSONArray row = new JSONArray();
        row.add(name);
        for (Object a : args) row.add(a);
        trace.add(row);
    }
    public static String bits(double value) { return String.format("d:%016x", Double.doubleToRawLongBits(value)); }
    public static boolean listed(String key, String value) {
        Object v = state.get(key);
        return v != null && ((JSONArray) v).contains(value);
    }
    public static boolean flag(String key) { return Boolean.TRUE.equals(state.get(key)); }
    public static int number(String key) { return ((Number) state.get(key)).intValue(); }
    public static int amount(int id) {
        Object v = ((JSONObject) state.get("held")).get(Integer.toString(id));
        return v == null ? 0 : ((Number) v).intValue();
    }
    @SuppressWarnings("unchecked")
    public static boolean take(int id, int amount) {
        int held = amount(id);
        if (held < amount) return false;
        ((JSONObject) state.get("held")).put(Integer.toString(id), (long) (held - amount));
        return true;
    }
    @SuppressWarnings("unchecked")
    public static void give(int id, int amount) {
        ((JSONObject) state.get("held")).put(Integer.toString(id), (long) (amount(id) + amount));
    }
    /** One more addition succeeds while `room` is above zero. */
    @SuppressWarnings("unchecked")
    public static boolean room() {
        int room = number("room");
        if (room <= 0) return false;
        state.put("room", (long) (room - 1));
        return true;
    }
}
