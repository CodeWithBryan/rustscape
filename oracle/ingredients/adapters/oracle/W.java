package oracle;

import core.game.dialogue.SkillDialogueHandler;
import core.game.interaction.UseWithHandler;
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
    public static final class Handler {
        public int id, type; public UseWithHandler handler;
    }
    public static final class Option {
        public int id; public String key; public Object handler;
    }
    public static final class Interaction {
        public String type; public int[] ids; public String[] options; public boolean persistent; public int distance;
        public kotlin.jvm.functions.Function3<Player, core.game.node.Node, Integer, Boolean> handler;
    }
    public static final class Use {
        public String type; public int[] used, with;
        public kotlin.jvm.functions.Function3<Player, core.game.node.Node, core.game.node.Node, Boolean> handler;
    }

    public static final Player player = new Player();
    public static final List<Handler> handlers = new ArrayList<>();
    public static final List<Option> options = new ArrayList<>();
    public static final List<Interaction> interactions = new ArrayList<>();
    public static final List<Use> uses = new ArrayList<>();
    public static JSONObject state;
    public static JSONArray trace;
    /** The SkillDialogueHandler the case's last open kept. */
    public static SkillDialogueHandler handler;
    /** The pulse the case's last PulseManager.run or pulser submit kept. */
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
    @SuppressWarnings("unchecked")
    public static JSONArray ints(int[] values) {
        JSONArray row = new JSONArray();
        for (int v : values) row.add(v);
        return row;
    }
    @SuppressWarnings("unchecked")
    public static JSONArray texts(String[] values) {
        JSONArray row = new JSONArray();
        for (String v : values) row.add(v);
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
    public static void interaction(String type, int[] ids, String[] options, boolean persistent, int distance,
                                   kotlin.jvm.functions.Function3<Player, core.game.node.Node, Integer, Boolean> handler) {
        Interaction i = new Interaction();
        i.type = type; i.ids = ids; i.options = options; i.persistent = persistent; i.distance = distance; i.handler = handler;
        interactions.add(i);
    }
    public static void useWith(String type, int[] used, int[] with,
                               kotlin.jvm.functions.Function3<Player, core.game.node.Node, core.game.node.Node, Boolean> handler) {
        Use u = new Use();
        u.type = type; u.used = used; u.with = with; u.handler = handler;
        uses.add(u);
    }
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
    /** RANDOM.nextInt(bound): the case's next declared draw (0 when none is left). */
    public static int draw(int bound) {
        emit("random", bound);
        JSONArray draws = (JSONArray) state.get("draws");
        if (draws == null || draws.isEmpty()) return 0;
        return ((Number) draws.remove(0)).intValue();
    }
    /** PulseManager.run: the pulse's class and delay, then its start(); the pulse is kept. */
    public static void run(Pulse run) {
        emit("run", run.getClass().getName(), run.getDelay());
        run.start();
        pulse = run;
    }
    /** GameWorld.getPulser().submit: the pulse's class and delay; the pulse is kept. */
    public static void submit(Pulse run) {
        emit("submit", run.getClass().getName(), run.getDelay(), run.isRunning());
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
