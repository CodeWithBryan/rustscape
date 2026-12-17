package core.game.node.item;

/** Adapter: an item's id and amount. */
public class Item {
    private final int id;
    private final int amount;
    public Item(int id) { this(id, 1); }
    public Item(int id, int amount) { this.id = id; this.amount = amount; }
    public int getId() { return id; }
    public int getAmount() { return amount; }
}
