package core.game.container;
import core.game.node.item.Item;
import oracle.W;
/** Adapter: the declared inventory, a map of amounts and the slots replaced. */
public final class Container {
    /** A removal succeeds when at least the amount is held. */
    public boolean remove(Item item) {
        boolean removed = W.take(item.getId(), item.getAmount());
        W.emit("remove", item.getId(), item.getAmount(), item.getSlot(), removed);
        return removed;
    }
    /** An addition always succeeds. */
    public boolean add(Item item) { W.give(item.getId(), item.getAmount()); W.emit("add", item.getId(), item.getAmount()); return true; }
    /** A slot outside the 28 throws as the original's array does. */
    public Item replace(Item item, int slot) {
        W.emit("replace", item.getId(), item.getAmount(), slot);
        if (slot < 0 || slot >= 28) throw new ArrayIndexOutOfBoundsException(slot);
        return null;
    }
}
