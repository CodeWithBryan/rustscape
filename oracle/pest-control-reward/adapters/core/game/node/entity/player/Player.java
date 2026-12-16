package core.game.node.entity.player;

import core.game.component.Component;
import core.game.node.entity.Entity;
import core.game.node.entity.player.link.ActivityData;
import core.game.node.item.Item;
import java.util.HashMap;
import java.util.Map;

/** Adapter: the player members the reward interface reaches, recorded and answered from the case's state. */
public class Player extends Entity {
    private final Map<String, Object> attributes = new HashMap<>();
    private final SavedData saved = new SavedData();
    private final PacketDispatch packets = new PacketDispatch();
    private final InterfaceManager interfaces = new InterfaceManager();
    private final Inventory inventory = new Inventory();
    private final DialogueInterpreter dialogues = new DialogueInterpreter();

    public Player(String name) { super(name); }

    public static final class SavedData {
        private final ActivityData activity = new ActivityData();
        public ActivityData getActivityData() { return activity; }
    }
    public static final class PacketDispatch {
        public void sendMessage(String text) { oracle.W.emit("message", text); }
        public void sendString(String text, int iface, int child) { oracle.W.emit("string", iface, child, text); }
    }
    public static final class InterfaceManager {
        public void open(Component c) { oracle.W.emit("open", c.getId()); }
        public boolean close() { oracle.W.emit("close"); return true; }
    }
    public static final class Inventory {
        public int freeSlots() { return oracle.W.freeSlots(); }
        public boolean add(Item item) { return oracle.W.add(item.getId(), item.getAmount()); }
    }
    public static final class DialogueInterpreter {
        public Object sendDialogue(String... lines) { oracle.W.emit("dialogue", java.util.Arrays.asList(lines)); return null; }
    }

    public SavedData getSavedData() { return saved; }
    public PacketDispatch getPacketDispatch() { return packets; }
    public InterfaceManager getInterfaceManager() { return interfaces; }
    public Inventory getInventory() { return inventory; }
    public DialogueInterpreter getDialogueInterpreter() { return dialogues; }

    @SuppressWarnings("unchecked")
    public <T> T getAttribute(String key, T fail) {
        Object v = attributes.get(key);
        T answer = v == null ? fail : (T) v;
        oracle.W.emit("getAttribute", key, oracle.W.show(answer));
        return answer;
    }
    public void setAttribute(String key, Object value) {
        oracle.W.emit("setAttribute", key, oracle.W.show(value));
        attributes.put(key, value);
    }
    public void removeAttribute(String key) {
        oracle.W.emit("removeAttribute", key);
        attributes.remove(key);
    }
}
