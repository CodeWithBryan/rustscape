package core.game.node.item;

/** Adapter: an item stack; its name and definition are the case's "defs". Not a port. */
public class Item extends core.game.node.Node {
    private final int id, amount;
    public Item(int id) { this(id, 1); }
    public Item(int id, int amount) { this.id = id; this.amount = amount; }
    @Override public int getId() { return id; }
    public int getAmount() { return amount; }
    public String getName() { return (String) oracle.W.def(id).get(0); }
    public core.cache.def.impl.ItemDefinition getDefinition() { return new core.cache.def.impl.ItemDefinition(id); }
}
