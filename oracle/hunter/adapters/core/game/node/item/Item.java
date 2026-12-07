package core.game.node.item;
import core.cache.def.impl.ItemDefinition;
/** Adapter: an item's id and amount; its name is the definition's. */
public class Item extends core.game.node.Node {
    private final int amount;
    public Item(int id) { this(id, 1); }
    public Item(int id, int amount) { super(null, null); this.id = id; this.amount = amount; }
    public int getAmount() { return amount; }
    public ItemDefinition getDefinition() { return ItemDefinition.forId(id); }
    @Override public String getName() { return ItemDefinition.forId(id).getName(); }
}
