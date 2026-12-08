package core.game.node.item;
import core.game.node.Node;
/** Adapter: id and amount. */
public class Item extends Node {
    private final int id, amount;
    public Item(int id) { this(id, 1); }
    public Item(int id, int amount) { this.id = id; this.amount = amount; }
    @Override public int getId() { return id; }
    public int getAmount() { return amount; }
    /** The original reads its definition's name (at construction; the declared names do not change within a case). */
    @Override public String getName() { return core.cache.def.impl.ItemDefinition.forId(id).getName(); }
    public core.cache.def.impl.ItemDefinition getDefinition() { return core.cache.def.impl.ItemDefinition.forId(id); }
}
