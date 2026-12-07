package core.game.node.entity.player;
import core.game.node.entity.Entity;
import core.game.node.item.Item;
import core.game.world.map.Location;
import oracle.W;
/** Adapter: the one player of a case. */
public final class Player extends Entity {
    private final Inventory inventory = new Inventory();
    private final Equipment equipment = new Equipment();
    private final PacketDispatch packets = new PacketDispatch();
    public Player() { super(null, null); }
    @Override public String getName() { return (String) W.state.get("name"); }
    @Override public Location getLocation() { return W.playerLocation(); }
    public void sendMessage(String message) { W.emit("message", message); }
    public Inventory getInventory() { return inventory; }
    public Equipment getEquipment() { return equipment; }
    public PacketDispatch getPacketDispatch() { return packets; }
    public static final class Inventory {
        public boolean containsItem(Item item) { W.emit("contains", item.getId(), item.getAmount()); return W.held(item.getId()) >= item.getAmount(); }
        public boolean contains(int id, int amount) { W.emit("contains", id, amount); return W.held(id) >= amount; }
        public int freeSlots() { W.emit("freeSlots"); return W.number("free"); }
        public boolean remove(Item item) { return W.remove(item); }
        public boolean remove(Item... items) {
            boolean all = true;
            for (Item item : items) all &= W.remove(item);
            return all;
        }
        public boolean add(Item... items) {
            for (Item item : items) W.add(item);
            return true;
        }
    }
    public static final class Equipment {
        public boolean containsItem(Item item) { W.emit("equipped", item.getId()); return W.equipped(item.getId()); }
    }
    public static final class PacketDispatch {
        public void sendMessage(String message) { W.emit("message", message); }
        public void sendPositionedGraphic(int id, int height, int delay, Location location) { W.emit("positionedGraphic", id, height, delay, W.loc(location)); }
    }
}
