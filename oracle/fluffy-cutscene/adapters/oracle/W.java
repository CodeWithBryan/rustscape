package oracle;

import content.global.skill.summoning.familiar.Familiar;
import core.game.activity.CutscenePlugin;
import core.game.dialogue.DialoguePlugin;
import core.game.node.entity.npc.NPC;
import core.game.node.entity.player.Player;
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
    public static Player player;
    public static Familiar familiar;
    public static JSONObject state;
    public static JSONArray trace;
    /** The interpreter's dialogue (getDialogue/setDialogue). */
    public static DialoguePlugin current;
    /** The pulses submitted to the world pulser, in order. */
    public static final List<Pulse> pulses = new ArrayList<>();
    /** The case's cutscene instance and its dialogue. */
    public static CutscenePlugin cutscene;
    public static DialoguePlugin dialogue;

    @SuppressWarnings("unchecked")
    public static void emit(String name, Object... args) {
        JSONArray row = new JSONArray();
        row.add(name);
        for (Object a : args) row.add(a);
        trace.add(row);
    }
    @SuppressWarnings("unchecked")
    public static JSONArray list(Object... values) {
        JSONArray row = new JSONArray();
        for (Object v : values) row.add(v);
        return row;
    }
    /** A stable name for an object the sources pass around. */
    public static Object label(Object o) {
        if (o == null) return null;
        if (o == player) return "player";
        if (o == familiar) return "familiar";
        if (o instanceof NPC) return "npc:" + ((NPC) o).getId();
        if (o == cutscene) return "cutscene";
        if (o instanceof CutscenePlugin) return "cutscene:other";
        if (o == dialogue) return "dialogue";
        if (o instanceof DialoguePlugin) return "dialogue:other";
        if (o instanceof Boolean || o instanceof Number || o instanceof String) return o;
        return o.getClass().getName();
    }
    public static int number(String key) { return ((Number) state.get(key)).intValue(); }
    public static int amount(int id) {
        Object held = state.get("held");
        Object v = held == null ? null : ((JSONObject) held).get(Integer.toString(id));
        return v == null ? 0 : ((Number) v).intValue();
    }
    @SuppressWarnings("unchecked")
    public static boolean take(int id, int amount) {
        int held = amount(id);
        if (held < amount) return false;
        JSONObject h = (JSONObject) state.get("held");
        if (h == null) { h = new JSONObject(); state.put("held", h); }
        h.put(Integer.toString(id), (long) (held - amount));
        return true;
    }
    /** GameWorld.getPulser().submit: the pulse's class, delay and node checks (read by reflection), then kept. */
    @SuppressWarnings("unchecked")
    public static void submit(Pulse pulse) {
        Object checks;
        try {
            java.lang.reflect.Field f = Pulse.class.getDeclaredField("checks");
            f.setAccessible(true);
            Object[] nodes = (Object[]) f.get(pulse);
            if (nodes == null) {
                checks = null;
            } else {
                JSONArray all = new JSONArray();
                for (Object n : nodes) all.add(label(n));
                checks = all;
            }
        } catch (ReflectiveOperationException e) {
            throw new IllegalStateException(e);
        }
        emit("submit", pulse.getClass().getName(), pulse.getDelay(), checks, pulses.size());
        pulses.add(pulse);
    }
}
