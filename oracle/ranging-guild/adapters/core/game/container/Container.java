package core.game.container;
import core.game.node.item.Item;
import oracle.W;
/**
 * Adapter: a container of the case, by kind ("inventory", "equipment", "bank"): its amounts are the declared
 * map of that name, changed by every add and remove; "<kind>AddFails" refuses every add.
 */
public class Container {
    private final String kind;
    public Container(String kind) { this.kind = kind; }
    public int getAmount(int id) { W.emit("getAmount", kind, id); return W.entry(kind, id); }
    public int getAmount(Item item) { W.emit("getAmount", kind, item.getId()); return W.entry(kind, item.getId()); }
    public boolean containsItem(Item item) {
        W.emit("containsItem", kind, item.getId(), item.getAmount());
        return W.entry(kind, item.getId()) >= item.getAmount();
    }
    public boolean add(Item item) {
        W.emit("add", kind, item.getId(), item.getAmount());
        if (W.flag(kind + "AddFails")) return false;
        W.setEntry(kind, item.getId(), W.entry(kind, item.getId()) + item.getAmount());
        return true;
    }
    public boolean remove(Item item) {
        W.emit("remove", kind, item.getId(), item.getAmount());
        int held = W.entry(kind, item.getId());
        if (held < item.getAmount()) return false;
        W.setEntry(kind, item.getId(), held - item.getAmount());
        return true;
    }
}
