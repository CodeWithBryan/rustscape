package oracle;

import content.global.skill.crafting.StuddedArmourPlugin.StudArmourPulse;
import content.global.skill.crafting.StuddedArmourPlugin.StuddedArmour;
import content.global.skill.crafting.armour.SnakeSkin;
import content.global.skill.crafting.armour.SnakeSkinPulse;
import content.region.fremennik.neitiznot.handlers.YakArmourPlugin;
import core.game.dialogue.SkillDialogueHandler;
import core.game.interaction.UseWithHandler;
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

    public static final Player player = new Player();
    public static final List<Handler> handlers = new ArrayList<>();
    public static JSONObject state;
    public static JSONArray trace;
    /** The SkillDialogueHandler the case's last open kept. */
    public static SkillDialogueHandler handler;
    /** The pulse the case's last PulseManager.run kept. */
    public static Pulse pulse;
    /** TanningInterface's on(324) handler and its component id. */
    public static Object iface;
    public static int ifaceId;
    /** The handler the case's last sendInputDialogue kept. */
    public static Object input;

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
    @SuppressWarnings("unchecked")
    public static void open(SkillDialogueHandler opened, String type, List<Integer> items) {
        handler = opened;
        JSONArray ids = new JSONArray();
        ids.addAll(items);
        emit("open", opened.getClass().getName(), opened.getPlayer() == player, type, ids);
    }
    public static String bits(double value) { return String.format("d:%016x", Double.doubleToRawLongBits(value)); }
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
            String kind, of;
            if (run instanceof StudArmourPulse) {
                kind = "studs";
                of = ((StuddedArmour) field(StudArmourPulse.class, run, "armour")).name();
            } else if (run instanceof YakArmourPlugin.YakArmourPulse) {
                kind = "yak";
                of = field(YakArmourPlugin.YakArmourPulse.class, run, "index").toString();
            } else {
                kind = "skin";
                of = ((SnakeSkin) field(SnakeSkinPulse.class, run, "skin")).name();
            }
            Object node = field(SkillPulse.class, run, "node");
            emit("run", kind, of, field(run.getClass(), run, "amount"), field(run.getClass(), run, "ticks"),
                 node == null ? null : ((core.game.node.Node) node).getId(), run.getDelay(), run.isRunning());
        } catch (ReflectiveOperationException e) {
            throw new IllegalStateException(e);
        }
        run.start();
        emit("started", run.isRunning());
        pulse = run;
    }
}
