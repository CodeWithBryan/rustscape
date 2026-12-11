package core.game.node.entity.player;
import core.game.node.entity.Entity;
import core.game.node.item.Item;
import oracle.W;
/**
 * Adapter: one player of a case. The declared state answers: `username`,
 * `artificial`, `levels`, `held` (inventory id -> amount), `bank`, `free`
 * (free slots), `boost` (the familiar's boost) and `room` (additions that
 * succeed, unlimited without one).
 */
public final class Player extends Entity {
    private final core.game.node.entity.skill.Skills skills = new core.game.node.entity.skill.Skills();
    private final core.game.dialogue.DialogueInterpreter interpreter = new core.game.dialogue.DialogueInterpreter();
    private final Inventory inventory = new Inventory();
    private final Bank bank = new Bank();
    private final PacketDispatch packets = new PacketDispatch();
    private final PulseManager pulses = new PulseManager();
    private final FamiliarManager familiars = new FamiliarManager();
    private final SavedData saved = new SavedData();
    @Override public int getId() { return 0; }
    public String getUsername() { return (String) W.state.get("username"); }
    public boolean isArtificial() { return W.flag("artificial"); }
    public core.game.node.entity.skill.Skills getSkills() { return skills; }
    public core.game.dialogue.DialogueInterpreter getDialogueInterpreter() { return interpreter; }
    public Inventory getInventory() { return inventory; }
    public Bank getBank() { return bank; }
    public PacketDispatch getPacketDispatch() { return packets; }
    public PulseManager getPulseManager() { return pulses; }
    public FamiliarManager getFamiliarManager() { return familiars; }
    public SavedData getSavedData() { return saved; }
    private final InterfaceManager interfaces = new InterfaceManager();
    public InterfaceManager getInterfaceManager() { return interfaces; }
    public static final class InterfaceManager {
        public void open(core.game.component.Component component) { W.emit("openComponent", component.getId()); }
    }
    public void sendMessage(String message) { W.emit("message", message); }
    public boolean animate(core.game.world.update.flag.context.Animation animation) {
        W.emit("animate", animation.getId());
        return true;
    }

    public static final class PacketDispatch {
        public void sendMessage(String message) { W.emit("message", message); }
    }
    public static final class FamiliarManager {
        public int getBoost(int skill) { int b = W.number("boost", 0); W.emit("familiarBoost", skill, b); return b; }
    }
    public static final class SavedData {
        private final GlobalData global = new GlobalData();
        public GlobalData getGlobalData() { return global; }
    }
    public static final class GlobalData {
        private long starSpriteDelay;
        public long getStarSpriteDelay() { return starSpriteDelay; }
        public void setStarSpriteDelay(long delay) { W.emit("starSpriteDelay", delay); starSpriteDelay = delay; }
    }
    /** pulseManager.run(pulse): recorded, kept for the driver, then the pulse's start(). */
    public static final class PulseManager {
        public void run(core.game.system.task.Pulse pulse) {
            W.emit("runPulse", pulse.getClass().getSimpleName());
            oracle.Oracle.pulse = pulse;
            pulse.start();
        }
    }
    public static final class Bank {
        public int getAmount(int id) { int a = W.amount("bank", id); W.emit("bankAmount", id, a); return a; }
    }
    public static final class Inventory {
        public int freeSlots() { int f = W.number("free", 28); W.emit("freeSlots", f); return f; }
        public boolean contains(int id, int amount) {
            boolean held = W.amount("held", id) >= amount;
            W.emit("contains", id, amount, held);
            return held;
        }
        public int getAmount(int id) { int a = W.amount("held", id); W.emit("amount", id, a); return a; }
        public boolean add(Item item) {
            int room = W.number("room", -1);
            boolean added = room != 0;
            if (room > 0) W.put("room", (long) (room - 1));
            if (added) W.setAmount("held", item.getId(), W.amount("held", item.getId()) + item.getAmount());
            W.emit("add", item.getId(), item.getAmount(), added);
            return added;
        }
        /** Container.add(item, player): added, or dropped on the ground under the player. */
        public boolean add(Item item, Player player) {
            int room = W.number("room", -1);
            boolean added = room != 0;
            if (room > 0) W.put("room", (long) (room - 1));
            if (added) W.setAmount("held", item.getId(), W.amount("held", item.getId()) + item.getAmount());
            W.emit("addOrDrop", item.getId(), item.getAmount(), added);
            return added;
        }
        public boolean remove(Item item) {
            int held = W.amount("held", item.getId());
            boolean removed = held >= item.getAmount();
            if (removed) W.setAmount("held", item.getId(), held - item.getAmount());
            W.emit("remove", item.getId(), item.getAmount(), removed);
            return removed;
        }
    }
}
