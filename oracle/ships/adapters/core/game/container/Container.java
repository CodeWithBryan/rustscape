package core.game.container;
import core.game.node.item.Item;
import oracle.W;
/**
 * Adapter: a container of the case, by kind ("inventory"): its amounts are the declared map of that name, changed
 * by every remove. "removeFails" refuses every remove.
 */
public class Container {
    private final String kind;
    public Container(String kind) { this.kind = kind; }
    private int held(int id) { return W.entry(kind, String.valueOf(id)); }
    public boolean contains(int id, int amount) { W.emit("contains", kind, id, amount); return held(id) >= amount; }
    public int getAmount(Item item) { W.emit("getAmount", kind, item.getId()); return held(item.getId()); }
    public boolean containsItem(Item item) {
        W.emit("containsItem", kind, item.getId(), item.getAmount());
        return held(item.getId()) >= item.getAmount();
    }
    public boolean remove(Item item) {
        W.emit("remove", kind, item.getId(), item.getAmount());
        if (W.flag("removeFails")) return false;
        int held = held(item.getId());
        if (held < item.getAmount()) return false;
        W.setEntry(kind, String.valueOf(item.getId()), (long) (held - item.getAmount()));
        return true;
    }
}
