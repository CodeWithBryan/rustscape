package core.game.node.item;
import core.cache.def.impl.ItemDefinition;
/** Adapter: an id and its definition. */
public class Item {
    private final int id;
    public Item(int id) { this.id = id; }
    public int getId() { return id; }
    public ItemDefinition getDefinition() { return ItemDefinition.forId(id); }
}
