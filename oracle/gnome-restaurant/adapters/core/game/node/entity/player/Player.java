package core.game.node.entity.player;
import core.game.component.Component;
import core.game.container.Container;
import core.game.dialogue.DialogueInterpreter;
import core.game.node.Node;
import core.game.node.entity.skill.Skills;
import core.game.world.update.flag.context.Animation;
import oracle.W;
/** Adapter: one case player (its index); every read and call is recorded and answered from the declared state. */
public final class Player extends Node {
    public final int index;
    private final Skills skills;
    private final Container inventory, bank;
    private final InterfaceManager interfaceManager = new InterfaceManager();
    private final PacketDispatch packetDispatch = new PacketDispatch();
    private final Animator animator = new Animator();
    private final DialogueInterpreter dialogueInterpreter;
    public Player(int index) {
        this.index = index;
        skills = new Skills(this);
        inventory = new Container(this, "inventory");
        bank = new Container(this, "bank");
        dialogueInterpreter = new DialogueInterpreter(this);
    }
    @Override public int getId() { return 0; }
    public Skills getSkills() { return skills; }
    public Container getInventory() { return inventory; }
    public Container getBank() { return bank; }
    public InterfaceManager getInterfaceManager() { return interfaceManager; }
    public PacketDispatch getPacketDispatch() { return packetDispatch; }
    public Animator getAnimator() { return animator; }
    public DialogueInterpreter getDialogueInterpreter() { return dialogueInterpreter; }
    public void lock() { W.emit("lock", index); }
    public void unlock() { W.emit("unlock", index); }
    public void sendMessage(String message) { W.emit("sendMessage", index, message); }
    private static String strip(String key) { return key.startsWith("/save:") ? key.substring(6) : key; }
    @SuppressWarnings("unchecked")
    public <T> T getAttribute(String key, T fail) {
        W.emit("getAttribute", index, key);
        Object v = W.attributes.get(index).get(key.replace("/save:", ""));
        return v != null ? (T) v : fail;
    }
    public void setAttribute(String key, Object value) {
        W.emit("setAttribute", index, key, W.json(value));
        W.attributes.get(index).put(strip(key), value);
    }
    public void removeAttribute(String key) {
        W.emit("removeAttribute", index, key);
        W.attributes.get(index).remove(key);
    }

    public final class InterfaceManager {
        public Component open(Component component) { W.emit("openInterface", index, component.getId()); return component; }
        public boolean close() { W.emit("closeInterfaces", index); return true; }
    }
    public final class PacketDispatch {
        public void sendItemOnInterface(int itemId, int amount, int interfaceId, int childId) {
            W.emit("sendItemOnInterface", index, itemId, amount, interfaceId, childId);
        }
    }
    public final class Animator {
        public boolean animate(Animation animation) { W.emit("animate", index, animation.getId()); return true; }
    }
}
