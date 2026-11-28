package oracle;

import content.global.skill.crafting.pottery.FirePotteryPulse;
import content.global.skill.crafting.pottery.PotteryItem;
import content.global.skill.crafting.pottery.PotteryPulse;
import core.game.dialogue.SkillDialogueHandler;
import core.game.interaction.UseWithHandler;
import core.game.node.Node;
import core.game.node.entity.player.Player;
import core.game.node.entity.skill.SkillPulse;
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
    public static final class Handler {
        public int id, type; public UseWithHandler handler;
    }
    public static final class Option {
        public int id; public String key; public Object handler;
    }

    public static final Player player = new Player();
    public static final List<Handler> handlers = new ArrayList<>();
    public static final List<Option> options = new ArrayList<>();
    public static JSONObject state;
    public static JSONArray trace;
    /** The SkillDialogueHandler the case's last open kept. */
    public static SkillDialogueHandler handler;
    /** The pulse the case's last PulseManager.run kept. */
    public static Pulse pulse;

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
    public static void addHandler(int id, int type, UseWithHandler handler) {
        Handler h = new Handler();
        h.id = id; h.type = type; h.handler = handler;
        handlers.add(h);
    }
    public static void option(int id, String key, Object handler) {
        Option o = new Option();
        o.id = id; o.key = key; o.handler = handler;
        options.add(o);
    }
    public static String bits(double value) { return String.format("d:%016x", Double.doubleToRawLongBits(value)); }
    public static int number(String key) { return ((Number) state.get(key)).intValue(); }
    public static boolean flag(String key) { return Boolean.TRUE.equals(state.get(key)); }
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
    private static Object field(Class<?> owner, Object of, String name) throws ReflectiveOperationException {
        java.lang.reflect.Field f = owner.getDeclaredField(name);
        f.setAccessible(true);
        return f.get(of);
    }
    /**
     * PulseManager.run: the pulse's class and fields as constructed (private ones read by reflection), then its
     * start(), as the original manager calls it; the pulse is kept whether or not it is running.
     */
    public static void run(Pulse run) {
        try {
            String kind = run instanceof PotteryPulse ? "spin" : "fire";
            if (!(run instanceof PotteryPulse) && !(run instanceof FirePotteryPulse)) throw new IllegalStateException(run.getClass().getName());
            Node node = (Node) field(SkillPulse.class, run, "node");
            emit("run", kind, ((PotteryItem) field(run.getClass(), run, "pottery")).name(), field(run.getClass(), run, "amount"),
                 field(run.getClass(), run, "ticks"), node == null ? null : (Object) node.getId(), run.getDelay(), run.isRunning());
        } catch (ReflectiveOperationException e) {
            throw new IllegalStateException(e);
        }
        run.start();
        emit("started", run.isRunning());
        pulse = run;
    }
    @SuppressWarnings("unchecked")
    public static void open(SkillDialogueHandler opened, String type, List<Integer> items) {
        handler = opened;
        JSONArray ids = new JSONArray();
        ids.addAll(items);
        emit("open", opened.getClass().getName(), opened.getPlayer() == player, type, ids);
    }
}
