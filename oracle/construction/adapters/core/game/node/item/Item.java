package core.game.node.item;

/** Adapter: an item's id and amount; getName answers "item<id>" (no item definitions are loaded). */
public class Item extends core.game.node.Node {
    private final int id, amount;
    public Item(int id) { this(id, 1); }
    public Item(int id, int amount) { this.id = id; this.amount = amount; }
    public int getId() { return id; }
    public int getAmount() { return amount; }
    public String getName() { return "item" + id; }
    public int getSlot() { throw oracle.W.unreached("Item.getSlot"); }
}
