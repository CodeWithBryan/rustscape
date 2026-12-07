package core.game.node.entity.player;
import core.game.component.Component;
import core.game.dialogue.DialogueFile;
import core.game.event.ResourceProducedEvent;
import core.game.node.entity.Entity;
import core.game.node.entity.impl.Animator;
import core.game.node.item.Item;
import core.game.system.task.Pulse;
import core.game.world.update.flag.context.Animation;
import oracle.W;
/** Adapter: the one player of a case. */
public final class Player extends Entity {
    private final Holder inventory = new Holder("inventory", "held"), bank = new Holder("bank", "bank");
    private final PacketDispatch packets = new PacketDispatch();
    private final DialogueInterpreter interpreter = new DialogueInterpreter();
    private final InterfaceManager interfaces = new InterfaceManager();
    private final Animator animator = new Animator();
    @Override public int getId() { return 0; }
    public Holder getInventory() { return inventory; }
    public Holder getBank() { return bank; }
    public PacketDispatch getPacketDispatch() { return packets; }
    public DialogueInterpreter getDialogueInterpreter() { return interpreter; }
    public InterfaceManager getInterfaceManager() { return interfaces; }
    public Animator getAnimator() { return animator; }
    public boolean animate(Animation animation) { return animator.animate(animation); }
    public void dispatch(Object event) {
        ResourceProducedEvent e = (ResourceProducedEvent) event;
        W.emit("resourceProduced", e.getItemId(), e.getAmount(), e.getSource() instanceof Player ? "player" : (Object) e.getSource().getId(), e.getOriginal());
    }
    /** Adapter: a declared container, a map of amounts (the inventory's additions take the declared room). */
    public static final class Holder {
        private final String name, key;
        Holder(String name, String key) { this.name = name; this.key = key; }
        public boolean contains(int id, int amount) { W.emit("contains", name, id, amount); return W.amount(key, id) >= amount; }
        public boolean containsItem(Item item) { return contains(item.getId(), item.getAmount()); }
        public int getAmount(int id) { W.emit("getAmount", id); return W.amount(key, id); }
        public int getAmount(Item item) { return getAmount(item.getId()); }
        public int freeSlots() { W.emit("freeSlots"); return W.number("free"); }
        public boolean remove(Item item) {
            boolean ok = W.take(key, item.getId(), item.getAmount());
            W.emit("invRemove", item.getId(), ok);
            return ok;
        }
        public boolean add(Item item) {
            boolean ok = W.room();
            if (ok) W.give(key, item.getId(), item.getAmount());
            W.emit("invAdd", item.getId(), ok);
            return ok;
        }
        public int getSlot(Item item) { W.emit("getSlot", name, item.getId()); return W.amount(key, item.getId()) > 0 ? W.number("slot") : -1; }
        public Item replace(Item item, int slot) { W.emit("replace", name, item.getId(), slot); W.give(key, item.getId(), item.getAmount()); return null; }
    }
    public static final class PacketDispatch {
        public void sendMessage(String message) { W.emit("packetMessage", message); }
    }
    public static final class DialogueInterpreter {
        public void close() { W.emit("closeDialogue"); }
        public void open(DialogueFile file, Object... args) { W.openFile(file); }
        public boolean open(int key, Object... args) { return W.openKey(key, args); }
        public Component sendOptions(Object title, String... options) {
            org.json.simple.JSONArray all = new org.json.simple.JSONArray();
            for (String o : options) all.add(o);
            W.emit("options", title, all);
            return null;
        }
    }
    public static final class InterfaceManager {
        public void openChatbox(Component component) { W.emit("openChatbox", component.getId()); }
        public void closeChatbox() { W.emit("closeChatbox"); }
    }
    /** Adapter: run records the pulse, starts it and keeps it for the driver. */
    public static final class PulseManager {
        public void run(Pulse pulse) { W.run(pulse); }
    }
}
