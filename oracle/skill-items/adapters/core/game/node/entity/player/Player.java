package core.game.node.entity.player;
import core.game.node.entity.Entity;
import core.game.node.item.Item;
import oracle.W;
/** Adapter: the one player of a case. */
public final class Player extends Entity {
    private final Inventory inventory = new Inventory();
    private final PacketDispatch packets = new PacketDispatch();
    private final core.game.node.entity.skill.Skills skills = new core.game.node.entity.skill.Skills();
    private final core.game.dialogue.DialogueInterpreter interpreter = new core.game.dialogue.DialogueInterpreter();
    public core.game.node.entity.skill.Skills getSkills() { return skills; }
    private final core.game.node.entity.impl.Animator animator = new core.game.node.entity.impl.Animator();
    public core.game.node.entity.impl.Animator getAnimator() { return animator; }
    public core.game.dialogue.DialogueInterpreter getDialogueInterpreter() { return interpreter; }
    public void lock(int ticks) { W.emit("playerLock", ticks); }
    public boolean animate(core.game.world.update.flag.context.Animation animation) {
        if (animation.getPriority() == null) W.emit("playerAnimate", animation.getId());
        else W.emit("playerAnimate", animation.getId(), animation.getPriority().name());
        return true;
    }
    private final InterfaceManager interfaces = new InterfaceManager();
    private final PulseManager pulses = new PulseManager();
    public boolean animate(core.game.world.update.flag.context.Animation animation, int delay) {
        W.emit("animateDelayed", animation.getId(), delay);
        return true;
    }
    private final core.game.node.entity.player.link.GlobalData global = new core.game.node.entity.player.link.GlobalData();
    private final SavedData saved = new SavedData();
    public SavedData getSavedData() { return saved; }
    public final class SavedData { public core.game.node.entity.player.link.GlobalData getGlobalData() { return global; } }
    public InterfaceManager getInterfaceManager() { return interfaces; }
    public PulseManager getPulseManager() { return pulses; }
    /** Adapter: close() recorded. */
    public static final class InterfaceManager {
        public boolean close() { W.emit("closeInterfaces"); return true; }
    }
    /** Adapter: run(pulse) records the pulse, then its start(). */
    public static final class PulseManager {
        public void run(core.game.system.task.Pulse pulse) { W.run(pulse); pulse.start(); }
        public void run(core.game.system.task.Pulse pulse, core.game.node.entity.impl.PulseType type) {
            W.emit("pulseType", type.name());
            W.run(pulse);
            pulse.start();
        }
    }
    @Override public int getId() { return 0; }
    /** The case's `username`, "oracle" without one. */
    public String getName() { return getUsername(); }
    private final Equipment equipment = new Equipment();
    public Equipment getEquipment() { return equipment; }
    /** Adapter: the equipment's add(item, fire, slot) answers the case's `equip` (true without one), setting `ammo`. */
    public static final class Equipment {
        public boolean add(Item item, boolean fire, int preferredSlot) {
            boolean added = !Boolean.FALSE.equals(W.state.get("equip"));
            if (added && preferredSlot == 13) W.setAmmo(item.getId(), item.getAmount());
            W.emit("equipAdd", item.getId(), item.getAmount(), fire, preferredSlot, added);
            return added;
        }
    }
    /** The case's `username`, "oracle" without one. */
    public String getUsername() { Object u = W.state.get("username"); return u == null ? "oracle" : (String) u; }
    private final core.game.node.entity.player.link.diary.AchievementDiaryManager diaries = new core.game.node.entity.player.link.diary.AchievementDiaryManager();
    public core.game.node.entity.player.link.diary.AchievementDiaryManager getAchievementDiaryManager() { return diaries; }
    public Inventory getInventory() { return inventory; }
    /** The case's `z` (0 without one). */
    public core.game.world.map.Location getLocation() { return new core.game.world.map.Location(0, 0, W.state.get("z") == null ? 0 : W.number("z")); }
    public PacketDispatch getPacketDispatch() { return packets; }
    public void sendMessage(String message) { W.emit("sendMessage", message); }
    @SuppressWarnings("unchecked")
    public void sendMessages(String... messages) {
        org.json.simple.JSONArray list = new org.json.simple.JSONArray();
        for (String m : messages) list.add(m);
        W.emit("sendMessages", list);
    }
    /** Adapter: the declared inventory, a map of amounts. */
    public static final class Inventory {
        /** At least the amount held. */
        public boolean contains(int id, int amount) {
            boolean held = W.amount(id) >= amount;
            W.emit("contains", id, amount, held);
            return held;
        }
        /** Each id held at least once. */
        @SuppressWarnings("unchecked")
        public boolean containItems(int... ids) {
            boolean all = true;
            org.json.simple.JSONArray list = new org.json.simple.JSONArray();
            for (int id : ids) { list.add(id); if (W.amount(id) < 1) all = false; }
            W.emit("containItems", list, all);
            return all;
        }
        /** The case's `slots` (ids or null), as items. */
        public Item[] toArray() {
            org.json.simple.JSONArray slots = (org.json.simple.JSONArray) W.state.get("slots");
            Item[] out = new Item[slots == null ? 0 : slots.size()];
            for (int i = 0; i < out.length; i++) out[i] = slots.get(i) == null ? null : new Item(((Number) slots.get(i)).intValue());
            return out;
        }
        /** Container.remove(Item...): each removal tried. */
        public boolean remove(Item... items) {
            boolean all = true;
            for (Item item : items) if (!remove(item)) all = false;
            return all;
        }
        /** Container.add(Item...): up to the first failure. */
        public boolean add(Item... items) {
            for (Item item : items) if (!add(item)) return false;
            return true;
        }
        /** At least the item's amount held. */
        public boolean containsItem(Item item) {
            boolean held = W.amount(item.getId()) >= item.getAmount();
            W.emit("containsItem", item.getId(), item.getAmount(), held);
            return held;
        }
        /** replace(null, slot, false): the slot's object (an event item placed there, else a new one) and the slot emptied. */
        public Item replace(Item item, int slot, boolean fire) {
            Integer id = W.slotId(slot);
            W.emit("replace", slot);
            Item old = null;
            if (id != null) {
                Item event = W.eventAt.get(slot);
                old = event != null && event.getId() == id ? event : new Item(id);
            }
            W.clearSlot(slot);
            W.eventAt.remove(slot);
            return old;
        }
        public void update() { W.emit("update"); }
        /** The slot's item, or a new Item(0). */
        public Item getNew(int slot) {
            Integer id = W.slotId(slot);
            W.emit("getNew", slot, id == null ? 0 : id);
            return id == null ? new Item(0) : new Item(id);
        }
        /** The first empty slot of 28, or -1. */
        public int freeSlot() {
            int free = -1;
            for (int i = 0; i < 28; i++) if (W.slotId(i) == null) { free = i; break; }
            W.emit("freeSlot", free);
            return free;
        }
        /** The case's `space` (true without one). */
        public boolean hasSpaceFor(Item item) {
            boolean space = !Boolean.FALSE.equals(W.state.get("space"));
            W.emit("hasSpaceFor", item.getId(), item.getAmount(), space);
            return space;
        }
        /** replace(item, slot): fired; a slot outside the 28 throws. */
        public Item replace(Item item, int slot) {
            if (slot < 0 || slot >= 28) throw new ArrayIndexOutOfBoundsException(slot);
            W.emit("replaceSlot", item.getId(), slot);
            return null;
        }
        /** The amount held of the item's id. */
        public int getAmount(Item item) {
            int amount = item == null ? 0 : W.amount(item.getId());
            W.emit("getAmount", item == null ? 0 : item.getId(), amount);
            return amount;
        }
        /** The case's declared answer. */
        public int freeSlots() { int free = W.number("free"); W.emit("freeSlots", free); return free; }
        /** A removal succeeds when at least the amount is held. */
        public boolean remove(Item item) {
            boolean removed = W.take(item.getId(), item.getAmount());
            W.emit("remove", item.getId(), item.getAmount(), removed);
            return removed;
        }
        /** An addition succeeds while the case's `room` lasts. */
        public boolean add(Item item) {
            boolean added = W.room();
            if (added) W.give(item.getId(), item.getAmount());
            W.emit("add", item.getId(), item.getAmount(), added);
            return added;
        }
    }
    public static final class PacketDispatch {
        public void sendMessage(String message) { W.emit("message", message); }
        public void sendString(String text, int interfaceId, int child) { W.emit("sendString", text, interfaceId, child); }
        public void sendAngleOnInterface(int interfaceId, int child, int zoom, int pitch, int yaw) {
            W.emit("sendAngle", interfaceId, child, zoom, pitch, yaw);
        }
    }
}
