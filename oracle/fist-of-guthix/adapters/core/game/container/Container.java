package core.game.container;

import core.game.node.entity.player.Player;
import core.game.node.item.Item;

/** Adapter: a player's inventory over the case's held counts; hasSpaceFor answers the case's "space". */
public class Container {
    private final Player owner;
    public Container(Player owner) { this.owner = owner; }
    public boolean containsItem(Item item) {
        boolean has = owner.held.getOrDefault(item.getId(), 0) >= item.getAmount();
        oracle.W.emit("containsItem", owner.name, item.getId(), item.getAmount(), has);
        return has;
    }
    public boolean hasSpaceFor(Item item) {
        Object v = oracle.W.state.get("space");
        boolean space = v == null || (Boolean) v;
        oracle.W.emit("hasSpaceFor", owner.name, item.getId(), item.getAmount(), space);
        return space;
    }
    public boolean remove(Item... items) {
        boolean all = true;
        for (Item item : items) {
            int have = owner.held.getOrDefault(item.getId(), 0);
            boolean ok = have >= item.getAmount();
            if (ok) owner.held.put(item.getId(), have - item.getAmount());
            oracle.W.emit("remove", owner.name, item.getId(), item.getAmount(), ok);
            all &= ok;
        }
        return all;
    }
    public boolean add(Item... items) {
        for (Item item : items) {
            owner.held.put(item.getId(), owner.held.getOrDefault(item.getId(), 0) + item.getAmount());
            oracle.W.emit("add", owner.name, item.getId(), item.getAmount());
        }
        return true;
    }
}
