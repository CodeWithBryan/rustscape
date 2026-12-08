package oracle;

import java.util.HashMap;
import java.util.Map;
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
            if (draws.isEmpty()) throw new IllegalStateException("draws exhausted");
            int v = Math.floorMod(((Number) draws.remove(0)).intValue(), bound);
            emit("random", bound, v);
            return v;
        }
    }

    public static JSONObject state;
    public static JSONArray trace;
    /** The player's timers by class (getOrStartTimer). */
    public static final Map<Class<?>, Object> timers = new HashMap<>();
    /** The patch definitions every case shares (FarmingPatch's companion reads them once). */
    public static JSONObject defs;

    @SuppressWarnings("unchecked")
    public static void emit(String name, Object... args) {
        JSONArray row = new JSONArray();
        row.add(name);
        for (Object a : args) row.add(a);
        trace.add(row);
    }
    public static String bits(double value) { return String.format("d:%016x", Double.doubleToRawLongBits(value)); }
    public static int number(String key) { return ((Number) state.get(key)).intValue(); }
    public static long now() { return ((Number) state.get("clock")).longValue(); }

    public static int varbit(int id) {
        Object v = ((JSONObject) state.get("varbits")).get(Integer.toString(id));
        return v == null ? 0 : ((Number) v).intValue();
    }
    @SuppressWarnings("unchecked")
    public static void setVarbit(int id, int value, boolean save) {
        ((JSONObject) state.get("varbits")).put(Integer.toString(id), (long) value);
        emit("setVarbit", id, value, save);
    }

    private static JSONObject def(int id) {
        return (JSONObject) ((JSONObject) defs.get("nodes")).get(Integer.toString(id));
    }
    public static String defName(int id) {
        JSONObject node = def(id);
        if (node != null) return (String) node.get("name");
        Object name = ((JSONObject) defs.get("names")).get(Integer.toString(id));
        return name == null ? "null" : (String) name;
    }
    public static int defVarbit(int id) {
        JSONObject node = def(id);
        return node == null ? -1 : ((Number) node.get("varbit")).intValue();
    }
    public static int[] defChildren(int id) {
        JSONObject node = def(id);
        if (node == null || node.get("children") == null) return null;
        JSONArray children = (JSONArray) node.get("children");
        int[] out = new int[children.size()];
        for (int i = 0; i < out.length; i++) out[i] = ((Number) children.get(i)).intValue();
        return out;
    }

    /** The pulses the case's handlers ran (PulseManager.run), in order. */
    public static final java.util.List<core.game.system.task.Pulse> pulses = new java.util.ArrayList<>();
    /** The scripts the case's handlers queued, in order. */
    public static final java.util.List<kotlin.jvm.functions.Function1<Integer, Boolean>> scripts = new java.util.ArrayList<>();
    /** The use-with handler UseWithPatchHandler registered. */
    public static kotlin.jvm.functions.Function3<core.game.node.entity.player.Player, core.game.node.Node, core.game.node.Node, Boolean> useWith;
    public static int[] useWithUsed, useWithWith;
    /** The use-with handler UseWithBinHandler registered (moved here by the driver). */
    public static kotlin.jvm.functions.Function3<core.game.node.entity.player.Player, core.game.node.Node, core.game.node.Node, Boolean> binUseWith;
    /** SceneryDefinition.handlers: each put recorded. */
    public static final class Handlers extends java.util.HashMap<String, Object> {
        private final int id;
        public Handlers(int id) { this.id = id; }
        @Override public Object put(String key, Object value) {
            emit("handler", id, key, value.getClass().getSimpleName());
            return super.put(key, value);
        }
    }

    public static void register(String type, int[] used, int[] with,
            kotlin.jvm.functions.Function3<core.game.node.entity.player.Player, core.game.node.Node, core.game.node.Node, Boolean> handler) {
        emit("register", type, used.length, with.length);
        useWith = handler; useWithUsed = used; useWithWith = with;
        registered.add(new Object[] {used, with, handler});
    }
    /** Every use-with handler registered, in order (SeedlingListener registers two). */
    public static final java.util.List<Object[]> registered = new java.util.ArrayList<>();
    public static void queue(int delay, String strength, boolean persist, kotlin.jvm.functions.Function1<Integer, Boolean> script) {
        emit("queue", delay, strength, persist);
        scripts.add(script);
    }
    /** entity.pulseManager. */
    public static final class Pulses {
        public void run(core.game.system.task.Pulse pulse) {
            emit("pulse", pulse.getDelay());
            pulses.add(pulse);
        }
    }
    /** player.inventory: the case's held amounts. */
    public static final class Inventory {
        public boolean containsItem(core.game.node.item.Item item) { return amount(item.getId()) >= item.getAmount(); }
        public boolean remove(core.game.node.item.Item item, boolean fire) {
            boolean ok = take(item.getId(), item.getAmount());
            emit("inventoryRemove", item.getId(), item.getAmount(), ok);
            return ok;
        }
        public boolean isFull() { return flag("full"); }
        /** Container.remove(Item): no slot holds the id (none held) is false; an amount below 1 of a held id is true. */
        public boolean remove(core.game.node.item.Item item) {
            int held = amount(item.getId());
            boolean ok = held > 0 && held >= item.getAmount();
            if (ok) take(item.getId(), Math.max(item.getAmount(), 0));
            emit("invRemove", item.getId(), item.getAmount(), ok);
            return ok;
        }
        public boolean contains(int id, int amount) { return amount(id) >= amount; }
        public int getAmount(int id) { return amount(id); }
        public boolean hasSpaceFor(core.game.node.item.Item item) { return flag("space"); }
        public int getAmount(core.game.node.item.Item item) { return amount(item.getId()); }
        /** Container.get(Item): the first of the case's "slots" holding the id, with its slot; null when none. */
        public core.game.node.item.Item get(core.game.node.item.Item item) {
            JSONArray slots = (JSONArray) state.get("slots");
            if (slots == null) return null;
            for (int i = 0; i < slots.size(); i++) {
                Object v = slots.get(i);
                if (v != null && ((Number) v).intValue() == item.getId()) {
                    core.game.node.item.Item found = new core.game.node.item.Item(item.getId(), 1);
                    found.setSlot(i);
                    return found;
                }
            }
            return null;
        }
        /** Container.replace(Item, slot): recorded. */
        public core.game.node.item.Item replace(core.game.node.item.Item item, int slot) {
            emit("invReplace", item.getId(), item.getAmount(), slot);
            return null;
        }
        /** The case's "slots": an id per slot (null: empty), each the held amount of its id. */
        public core.game.node.item.Item[] toArray() {
            JSONArray slots = (JSONArray) state.get("slots");
            core.game.node.item.Item[] out = new core.game.node.item.Item[slots.size()];
            for (int i = 0; i < out.length; i++) {
                Object v = slots.get(i);
                if (v != null) out[i] = new core.game.node.item.Item(((Number) v).intValue(), 1);
            }
            return out;
        }
        @SuppressWarnings("unchecked")
        public boolean add(core.game.node.item.Item item) {
            ((JSONObject) state.get("held")).put(Integer.toString(item.getId()), (long) (amount(item.getId()) + item.getAmount()));
            emit("inventoryAdd", item.getId(), item.getAmount());
            return true;
        }
    }
    /** player.bank: the case's "bank" amounts (an id is in a slot when its amount is above 0). */
    public static final class Bank {
        private static JSONObject held() { return (JSONObject) state.get("bank"); }
        private static int banked(int id) {
            Object v = held() == null ? null : held().get(Integer.toString(id));
            return v == null ? 0 : ((Number) v).intValue();
        }
        public core.game.node.item.Item get(core.game.node.item.Item item) {
            return banked(item.getId()) > 0 ? new core.game.node.item.Item(item.getId(), banked(item.getId())) : null;
        }
        @SuppressWarnings("unchecked")
        public boolean remove(core.game.node.item.Item item) {
            int held = banked(item.getId());
            boolean ok = held > 0 && held >= item.getAmount();
            if (ok) held().put(Integer.toString(item.getId()), (long) (held - item.getAmount()));
            emit("bankRemove", item.getId(), item.getAmount(), ok);
            return ok;
        }
        @SuppressWarnings("unchecked")
        public boolean add(core.game.node.item.Item item) {
            held().put(Integer.toString(item.getId()), (long) (banked(item.getId()) + item.getAmount()));
            emit("bankAdd", item.getId(), item.getAmount());
            return true;
        }
    }
    /** player.familiarManager: a Giant entity when the case says so. */
    public static final class Familiars {
        public Object getFamiliar() {
            if (flag("ent")) return new content.global.skill.summoning.familiar.GiantEntNPC();
            return flag("wolp") ? new content.global.skill.summoning.familiar.WolpertingerNPC() : null;
        }
    }
    /** player.interfaceManager. */
    public static final class Interfaces {
        public void open(core.game.component.Component c) { emit("openInterface", c.getId()); }
    }
    /** player.dialogueInterpreter. */
    public static final class Dialogues {
        public void sendDialogues(int npcId, core.game.dialogue.FacialExpression e, String... messages) {
            emit("npcDialogue", npcId, e == null ? -1 : e.getAnimationId(), String.join("|", messages));
        }
    }
    /** The interface listeners registered (InterfaceListener.on/onOpen/onClose). */
    public static final Map<Integer, kotlin.jvm.functions.Function6<core.game.node.entity.player.Player, core.game.component.Component, Integer, Integer, Integer, Integer, Boolean>> ifaceButtons = new HashMap<>();
    public static final Map<Integer, kotlin.jvm.functions.Function2<core.game.node.entity.player.Player, core.game.component.Component, Boolean>> ifaceOpens = new HashMap<>();
    public static final Map<Integer, kotlin.jvm.functions.Function2<core.game.node.entity.player.Player, core.game.component.Component, Boolean>> ifaceCloses = new HashMap<>();
    /** The input dialogue's handler (sendInputDialogue), kept for the driver. */
    public static kotlin.jvm.functions.Function1<Object, kotlin.Unit> input;
    /** The use-any-with handler LeprechaunNoter registered. */
    public static kotlin.jvm.functions.Function3<core.game.node.entity.player.Player, core.game.node.Node, core.game.node.Node, Boolean> useAny;
    /** The `on` listeners registered by option (InteractionListener.on(type, *options)). */
    public static final Map<String, kotlin.jvm.functions.Function2<core.game.node.entity.player.Player, core.game.node.Node, Boolean>> onHandlers = new HashMap<>();
    /** The DialogueFile the last openDialogue opened (or the driver made). */
    public static core.game.dialogue.DialogueFile file;
    /** The case's FarmingPatchZone, made on first use. */
    public static content.global.skill.farming.FarmingPatchZone zone;
    /** The DigUpPatchDialogue the driver opened. */
    public static core.game.dialogue.DialoguePlugin plugin;
    public static boolean listed(String key, int id) {
        Object v = state.get(key);
        return v != null && ((JSONArray) v).contains((long) id);
    }
    public static int noteId(int id) {
        Object notes = state.get("notes");
        Object v = notes == null ? null : ((JSONObject) notes).get(Integer.toString(id));
        return v == null ? -1 : ((Number) v).intValue();
    }
    /** FarmingPatchZone's players, one per entry of the case's "zone" list (made at the case's start). */
    public static final java.util.List<core.game.node.entity.player.Player> zonePlayers = new java.util.ArrayList<>();
    public static int zoneIndex(Object entity) {
        for (int i = 0; i < zonePlayers.size(); i++) if (zonePlayers.get(i) == entity) return i;
        return -1;
    }
    private static JSONObject zoneEntry(Object entity) {
        int i = zoneIndex(entity);
        if (i < 0) throw new IllegalStateException("not a zone player");
        return (JSONObject) ((JSONArray) state.get("zone")).get(i);
    }
    public static boolean zoneFlag(Object entity, String key) {
        if (zoneIndex(entity) < 0) return false;
        return Boolean.TRUE.equals(zoneEntry(entity).get(key));
    }
    public static int zoneNumber(Object entity, String key) { return ((Number) zoneEntry(entity).get(key)).intValue(); }
    public static boolean flag(String key) { return Boolean.TRUE.equals(state.get(key)); }
    public static int amount(int id) {
        Object v = ((JSONObject) state.get("held")).get(Integer.toString(id));
        return v == null ? 0 : ((Number) v).intValue();
    }
    @SuppressWarnings("unchecked")
    private static boolean take(int id, int amount) {
        int held = amount(id);
        boolean ok = held >= amount;
        if (ok) ((JSONObject) state.get("held")).put(Integer.toString(id), (long) (held - amount));
        return ok;
    }
    public static boolean remove(int id, int amount) {
        boolean ok = take(id, amount);
        emit("remove", id, amount, ok);
        return ok;
    }
    @SuppressWarnings("unchecked")
    public static boolean add(int id, int amount) {
        ((JSONObject) state.get("held")).put(Integer.toString(id), (long) (amount(id) + amount));
        emit("add", id, amount);
        return true;
    }
    public static String itemName(int id) {
        Object own = state == null ? null : state.get("itemNames");
        if (own != null && ((JSONObject) own).containsKey(Integer.toString(id))) return (String) ((JSONObject) own).get(Integer.toString(id));
        Object v = ((JSONObject) defs.get("items")).get(Integer.toString(id));
        return v == null ? "null" : (String) v;
    }
    public static int duration(int id) {
        Object v = ((JSONObject) defs.get("durations")).get(Integer.toString(id));
        return v == null ? 0 : ((Number) v).intValue();
    }
}
