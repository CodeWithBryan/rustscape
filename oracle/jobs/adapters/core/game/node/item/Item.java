package core.game.node.item;

/** Adapter: an item's id, amount and its definition's name (the case's "names"). Not a port. */
public class Item extends core.game.node.Node {
    private final int id, amount;
    public Item(int id) { this(id, 1); }
    public Item(int id, int amount) { this.id = id; this.amount = amount; }
    @Override public int getId() { return id; }
    public int getAmount() { return amount; }
    public String getName() { return oracle.W.itemName(id); }
}
