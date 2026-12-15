package core.game.node.item;
/** Adapter: an item id and amount. */
public class Item {
    private final int id, amount;
    public Item(int id) { this(id, 1); }
    public Item(int id, int amount) { this.id = id; this.amount = amount; }
    public int getId() { return id; }
    public int getAmount() { return amount; }
}
