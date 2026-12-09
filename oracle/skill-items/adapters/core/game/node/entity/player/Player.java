package core.game.node.entity.player;
import core.game.node.entity.Entity;
import core.game.node.item.Item;
import oracle.W;
/** Adapter: the one player of a case. */
public final class Player extends Entity {
    private final Inventory inventory = new Inventory();
    private final PacketDispatch packets = new PacketDispatch();
    @Override public int getId() { return 0; }
    public Inventory getInventory() { return inventory; }
    public PacketDispatch getPacketDispatch() { return packets; }
    public void sendMessage(String message) { W.emit("sendMessage", message); }
    /** Adapter: the declared inventory, a map of amounts. */
    public static final class Inventory {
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
    }
}
