package oracle;

import core.game.dialogue.DialogueFile;
import core.game.dialogue.DialoguePlugin;
import core.game.dialogue.SkillDialogueHandler;
import core.game.interaction.UseWithHandler;
import core.game.node.Node;
import core.game.node.entity.player.Player;
import core.game.system.task.Pulse;
import java.util.ArrayList;
import java.util.HashMap;
import java.util.LinkedHashMap;
import java.util.List;
import java.util.Map;
import kotlin.jvm.functions.Function1;
import kotlin.jvm.functions.Function3;
import org.json.simple.JSONArray;
import org.json.simple.JSONObject;

/**
 * The recording world of one case. Answers come from the case's declared
 * state; they are service inputs, not ports of the original subsystems.
 */
public final class W {
    public static final class Registration {
        public String type, owner; public int[] used, with; public boolean single; public Function3<Player, Node, Node, Boolean> handler;
    }
    public static final class Handler { public int id, type; public UseWithHandler handler; }
    /** RandomFunction.RANDOM: each draw is the case's next declared one. */
    public static final class Draws extends java.util.Random {
        @Override public int nextInt(int bound) {
            JSONArray draws = (JSONArray) state.get("draws");
            int v = ((Number) draws.remove(0)).intValue();
            emit("random", bound, v);
            return v;
        }
    }

    public static final List<Registration> registrations = new ArrayList<>();
    /** InteractionListeners.useWithListeners: "used:with:type" to a registration. */
    public static final Map<String, Registration> useWith = new HashMap<>();
    public static final List<Handler> handlers = new ArrayList<>();
    public static final Map<Integer, Map<String, Object>> scenery = new LinkedHashMap<>();
    public static final Map<Integer, DialoguePlugin> dialogues = new LinkedHashMap<>();
    public static final Map<Integer, String> names = new HashMap<>();
    public static String owner;
    public static JSONObject state;
    public static JSONArray trace;
    public static SkillDialogueHandler handler;
    public static DialogueFile file;
    public static DialoguePlugin plugin;
    public static Pulse pulse, world;
    public static final List<Function1<Integer, Boolean>> scripts = new ArrayList<>();

    @SuppressWarnings("unchecked")
    public static void emit(String name, Object... args) {
        JSONArray row = new JSONArray();
        row.add(name);
        for (Object a : args) row.add(a);
        trace.add(row);
    }
    /** InteractionListeners.add: the Int overload validates both keys and throws, the IntArray one overwrites. */
    public static void register(String type, int[] used, int[] with, boolean single, Function3<Player, Node, Node, Boolean> handler) {
        Registration r = new Registration();
        r.type = type; r.used = used; r.with = with; r.single = single; r.handler = handler; r.owner = owner;
        int ordinal = core.game.interaction.IntType.valueOf(type).ordinal();
        for (int u : used) for (int w : with) {
            String key = u + ":" + w + ":" + ordinal, alt = w + ":" + u + ":" + ordinal;
            if (single && (useWith.containsKey(key) || useWith.containsKey(alt)))
                throw new IllegalStateException("Usewith using " + u + " with " + w + " already in use");
            useWith.put(key, r);
        }
        registrations.add(r);
    }
    public static void addHandler(int id, int type, UseWithHandler h) {
        Handler r = new Handler();
        r.id = id; r.type = type; r.handler = h;
        handlers.add(r);
    }
    public static Map<String, Object> sceneryHandlers(int id) { return scenery.computeIfAbsent(id, k -> new LinkedHashMap<>()); }
    public static String bits(double value) { return String.format("d:%016x", Double.doubleToRawLongBits(value)); }
    public static int number(String key) { return ((Number) state.get(key)).intValue(); }
    public static int amount(String key, int id) {
        Object v = ((JSONObject) state.get(key)).get(Integer.toString(id));
        return v == null ? 0 : ((Number) v).intValue();
    }
    public static int amount(int id) { return amount("held", id); }
    @SuppressWarnings("unchecked")
    public static boolean take(String key, int id, int amount) {
        int held = amount(key, id);
        if (held < amount) return false;
        ((JSONObject) state.get(key)).put(Integer.toString(id), (long) (held - amount));
        return true;
    }
    @SuppressWarnings("unchecked")
    public static void give(String key, int id, int amount) {
        ((JSONObject) state.get(key)).put(Integer.toString(id), (long) (amount(key, id) + amount));
    }
    /** An inventory addition succeeds while the declared room lasts. */
    @SuppressWarnings("unchecked")
    public static boolean room() {
        int room = number("room");
        if (room <= 0) return false;
        state.put("room", (long) (room - 1));
        return true;
    }
    public static boolean remove(int id, int amount) {
        boolean ok = take("held", id, amount);
        emit("removeItem", id, amount, ok);
        return ok;
    }
    public static boolean add(int id, int amount) {
        boolean ok = room();
        if (ok) give("held", id, amount);
        emit("addItem", id, amount, ok);
        return ok;
    }
    public static void addOrDrop(int id, int amount) { give("held", id, amount); emit("addItemOrDrop", id, amount); }
    public static void replaceSlot(int slot, int id, Integer current) {
        if (current != null) take("held", current, 1);
        give("held", id, 1);
        emit("replaceSlot", slot, id, current);
    }
    @SuppressWarnings("unchecked")
    public static <T> T attribute(String attribute, T fallback) {
        emit("getAttribute", attribute);
        Object v = ((JSONObject) state.get("attributes")).get(attribute);
        return v == null ? fallback : (T) v;
    }
    public static void queue(int delay, String strength, boolean persist, Function1<Integer, Boolean> body) {
        scripts.add(body);
        emit("queue", delay, strength, persist);
    }
    @SuppressWarnings("unchecked")
    public static void open(SkillDialogueHandler opened, String type, List<Integer> items) {
        handler = opened;
        JSONArray ids = new JSONArray();
        ids.addAll(items);
        emit("open", type, ids);
    }
    /** DialogueInterpreter.open(file): the EmptyPlugin hands the file handle(0, 0 - 1). */
    public static void openFile(DialogueFile opened) {
        file = opened;
        opened.setPlayer(Oracle.PLAYER);
        emit("openFile", opened.getClass().getSimpleName());
        opened.handle(0, -1);
    }
    /** DialogueInterpreter.open(key, args): a registered plugin's new instance, opened. */
    @SuppressWarnings("unchecked")
    public static boolean openKey(int key, Object[] args) {
        JSONArray all = new JSONArray();
        for (Object a : args) all.add(a);
        emit("openKey", key, all);
        DialoguePlugin prototype = dialogues.get(key);
        if (prototype == null) return false;
        plugin = prototype.newInstance(Oracle.PLAYER);
        if (!plugin.open(args.length < 1 ? new Object[] { key } : args)) { plugin = null; return false; }
        return true;
    }
    /** PulseManager.run: the pulse's class and delay, its start(), and the pulse kept. */
    public static void run(Pulse run) {
        emit("run", run.getClass().getName(), run.getDelay());
        run.start();
        emit("started", run.isRunning());
        pulse = run;
    }
    /** GameWorld.Pulser.submit. */
    public static void submit(Pulse run) {
        emit("submit", run.getClass().getName(), run.getDelay());
        world = run;
    }
    public static String name(int id) {
        JSONObject own = (JSONObject) state.get("names");
        String key = Integer.toString(id);
        if (own != null && own.containsKey(key)) return (String) own.get(key);
        return names.get(id);
    }
}
