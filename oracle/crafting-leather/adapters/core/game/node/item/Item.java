package core.game.node.item;
import core.game.node.Node;
/**
 * Adapter: id, amount and slot. The original takes its name from the item's definition when it is constructed; here
 * the name is the declared one, read when asked and not recorded.
 */
public class Item extends Node {
    private final int id, amount;
    private int slot = -1;
    public Item(int id) { this(id, 1); }
    public Item(int id, int amount) { this.id = id; this.amount = amount; }
    @Override public int getId() { return id; }
    @Override public String getName() { return core.cache.def.impl.ItemDefinition.declared(id); }
    public int getAmount() { return amount; }
    public int getSlot() { return slot; }
    public void setSlot(int slot) { this.slot = slot; }
}
