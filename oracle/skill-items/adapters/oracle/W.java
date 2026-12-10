package oracle;

import core.game.dialogue.SkillDialogueHandler;
import core.game.node.Node;
import core.game.node.entity.player.Player;
import core.game.node.item.Item;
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
    public static final class OnRegistration {
        public String type; public int id; public String[] options;
        public kotlin.jvm.functions.Function2<Player, Node, Boolean> handler;
    }
    public static final List<OnRegistration> ons = new ArrayList<>();
    public static void registerOn(String type, int id, String[] options, kotlin.jvm.functions.Function2<Player, Node, Boolean> handler) {
        OnRegistration r = new OnRegistration();
        r.type = type; r.id = id; r.options = options; r.handler = handler;
        ons.add(r);
    }
    /** Every pulse run or submitted in the case, in order. */
    public static final List<Pulse> pulses = new ArrayList<>();
    /** Pulser.submit: recorded and kept. */
    public static void submit(Pulse run) {
        emit("submit", run.getClass().getSimpleName().isEmpty() ? "anonymous" : run.getClass().getSimpleName(), run.getDelay());
        pulses.add(run);
    }
    /** The case's `durations` (id -> ticks), 1 without one. */
    public static int duration(int id) {
        Object d = state.get("durations");
        Object v = d == null ? null : ((JSONObject) d).get(Integer.toString(id));
        return v == null ? 1 : ((Number) v).intValue();
    }
    public static JSONObject state;
    /** The plugins ClassScanner.definePlugin defined. */
    public static final List<Object> defined = new ArrayList<>();
    /** InterfaceListener registrations: `on(id)` and `onOpen(id)`, by interface. */
    public static final java.util.Map<Integer, kotlin.jvm.functions.Function6<Player, core.game.component.Component, Integer, Integer, Integer, Integer, Boolean>> ifaceOn = new java.util.HashMap<>();
    public static final java.util.Map<Integer, kotlin.jvm.functions.Function2<Player, core.game.component.Component, Boolean>> ifaceOpen = new java.util.HashMap<>();
    /** ComponentDefinition.put(id, plugin): the component plugins by interface. */
    public static final java.util.Map<Integer, core.game.component.ComponentPlugin> componentPlugins = new java.util.TreeMap<>();
    /** The case's `varbits` (id -> value, 0 without one). */
    public static int varbit(int id) {
        Object v = state.get("varbits");
        Object x = v == null ? null : ((JSONObject) v).get(Integer.toString(id));
        return x == null ? 0 : ((Number) x).intValue();
    }
    @SuppressWarnings("unchecked")
    public static void setVarbit(int id, int value) {
        JSONObject v = (JSONObject) state.get("varbits");
        if (v == null) { v = new JSONObject(); state.put("varbits", v); }
        v.put(Integer.toString(id), (long) value);
    }
    /** The case's `ammo` ([id, amount], or none): the equipment's AMMO slot. */
    public static Item ammo() {
        JSONArray a = (JSONArray) state.get("ammo");
        return a == null ? null : new Item(((Number) a.get(0)).intValue(), ((Number) a.get(1)).intValue());
    }
    @SuppressWarnings("unchecked")
    public static void setAmmo(int id, int amount) {
        JSONArray a = new JSONArray();
        a.add((long) id);
        a.add((long) amount);
        state.put("ammo", a);
    }
    /** The DialogueFile openDialogue opened last. */
    public static core.game.dialogue.DialogueFile file;
    /** The dialogue action added last. */
    public static core.game.dialogue.DialogueAction action;
    /** DialogueInterpreter.open(key, args): the driver opens the key's plugin. */
    public static java.util.function.BiFunction<Integer, Object[], Boolean> opener;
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
        pulses.add(run);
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
    /** The event items in their slots (the case's `slots` holding their ids), by slot. */
    public static final java.util.Map<Integer, Item> eventAt = new java.util.HashMap<>();
    /** The case's `slots` padded to the inventory's 28 (null an empty slot). */
    public static Integer slotId(int slot) {
        if (slot < 0 || slot >= 28) throw new ArrayIndexOutOfBoundsException(slot);
        JSONArray slots = (JSONArray) state.get("slots");
        if (slots == null || slot >= slots.size() || slots.get(slot) == null) return null;
        return ((Number) slots.get(slot)).intValue();
    }
    @SuppressWarnings("unchecked")
    public static void clearSlot(int slot) {
        JSONArray slots = (JSONArray) state.get("slots");
        if (slots != null && slot < slots.size()) slots.set(slot, null);
    }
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
