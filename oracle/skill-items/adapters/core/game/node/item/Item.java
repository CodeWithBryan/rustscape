package core.game.node.item;
import core.game.node.Node;
/** Adapter: id, amount, slot and the case's declared name. */
public class Item extends Node {
    private final int id, amount;
    private int slot = -1;
    public Item(int id) { this(id, 1); }
    public Item(int id, int amount) { this.id = id; this.amount = amount; }
    @Override public int getId() { return id; }
    @Override public String getName() { return oracle.W.name(id); }
    public int getAmount() { return amount; }
    public core.cache.def.impl.ItemDefinition getDefinition() { return core.cache.def.impl.ItemDefinition.forId(id); }
    public int getSlot() { return slot; }
    public void setSlot(int slot) { this.slot = slot; }
}
