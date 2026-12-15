package core.game.container;
import core.game.node.item.Item;
import oracle.W;
/** Adapter: the inventory over the case's declared items (id to amount); every call recorded. */
public final class Container {
    public boolean contains(int id, int amount) { W.emit("contains", id, amount); return W.amount(id) >= amount; }
    public boolean containsItem(Item item) { W.emit("containsItem", item.getId(), item.getAmount()); return W.amount(item.getId()) >= item.getAmount(); }
    public boolean remove(Item item) {
        W.emit("remove", item.getId(), item.getAmount());
        int have = W.amount(item.getId());
        if (have < item.getAmount()) return false;
        W.setAmount(item.getId(), have - item.getAmount());
        return true;
    }
    public boolean add(Item item) {
        W.emit("add", item.getId(), item.getAmount());
        W.setAmount(item.getId(), W.amount(item.getId()) + item.getAmount());
        return true;
    }
}
