package core.game.node.entity.player;

import core.game.node.entity.Entity;
import core.game.node.item.Item;
import core.game.world.map.Location;
import core.game.world.update.flag.context.Animation;
import oracle.W;
import org.json.simple.JSONObject;

/**
 * Adapter: a named player of the case; its interfaces, locks, location, inventory and equipment are declared, its calls
 * recorded. The inventory is a map of id to amount: contains, containsItem and remove(Item) have Container's meaning
 * for it (remove is all of the item's amount or nothing).
 */
public class Player extends Entity {
    public final String name;
    public Player(String name) { this.name = name; }
    private JSONObject declared() { return W.player(name); }
    private boolean flag(String key) { return Boolean.TRUE.equals(declared().get(key)); }
    private JSONObject map(String key) { return (JSONObject) declared().get(key); }
    private int amount(String container, int id) {
        Object v = map(container).get(Integer.toString(id));
        return v == null ? 0 : ((Number) v).intValue();
    }

    public final class PacketDispatch {
        public void sendMessage(String message) { W.emit("message", name, message); }
    }
    public final class InterfaceManager {
        public boolean isOpened() { W.emit("isOpened", name); return flag("opened"); }
        public boolean hasChatbox() { W.emit("hasChatbox", name); return flag("chatbox"); }
    }
    public final class Locks {
        public boolean isMovementLocked() { W.emit("isMovementLocked", name); return flag("movementLocked"); }
    }
    public final class Inventory {
        public boolean contains(int id, int amount) { W.emit("contains", name, id, amount); return amount(id) >= amount; }
        public boolean containsItem(Item item) { W.emit("containsItem", name, item.getId(), item.getAmount()); return amount(item.getId()) >= item.getAmount(); }
        @SuppressWarnings("unchecked")
        public boolean remove(Item item) {
            W.emit("remove", name, item.getId(), item.getAmount());
            int have = amount(item.getId());
            if (have < item.getAmount()) return false;
            if (have == item.getAmount()) map("inventory").remove(Integer.toString(item.getId()));
            else map("inventory").put(Integer.toString(item.getId()), (long) (have - item.getAmount()));
            return true;
        }
        @SuppressWarnings("unchecked")
        public boolean add(Item item) {
            W.emit("add", name, item.getId(), item.getAmount());
            map("inventory").put(Integer.toString(item.getId()), (long) (amount(item.getId()) + item.getAmount()));
            return true;
        }
        private int amount(int id) { return Player.this.amount("inventory", id); }
    }
    public final class Equipment {
        public boolean contains(int id, int amount) { W.emit("equipmentContains", name, id, amount); return Player.this.amount("equipment", id) >= amount; }
    }
    public PacketDispatch getPacketDispatch() { return new PacketDispatch(); }
    public InterfaceManager getInterfaceManager() { return new InterfaceManager(); }
    public Locks getLocks() { return new Locks(); }
    public Inventory getInventory() { return new Inventory(); }
    public Equipment getEquipment() { return new Equipment(); }
    public Location getLocation() {
        org.json.simple.JSONArray at = (org.json.simple.JSONArray) declared().get("at");
        return new Location(((Number) at.get(0)).intValue(), ((Number) at.get(1)).intValue(), ((Number) at.get(2)).intValue());
    }
    public boolean animate(Animation animation) { W.emit("animate", name, animation.id); return true; }

    @SuppressWarnings("unchecked")
    public void setAttribute(String key, Object value) {
        W.emit("setAttribute", name, key, value);
        map("attributes").put(key, value);
    }
    @SuppressWarnings("unchecked")
    public <T> T getAttribute(String key, T fail) {
        W.emit("getAttribute", name, key, fail);
        Object v = map("attributes").get(key);
        if (v instanceof Long) v = ((Long) v).intValue();
        return v == null ? fail : (T) v;
    }
    @Override
    public void removeAttribute(String key) {
        W.emit("removeAttribute", name, key);
        map("attributes").remove(key);
    }
}
