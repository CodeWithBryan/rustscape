package core.game.node.item;

/** Adapter: an item id and amount. Not a port. */
public class Item extends core.game.node.Node {
    private final int amount;
    public Item(int id) { this(id, 1); }
    public Item(int id, int amount) { this.id = id; this.amount = amount; }
    public int getAmount() { return amount; }
}
