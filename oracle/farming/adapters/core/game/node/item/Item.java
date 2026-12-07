package core.game.node.item;

/** Adapter: id, amount (settable) and the case's declared name. */
public class Item extends core.game.node.Node {
    private final int id;
    private int amount;
    public Item(int id) { this(id, 1); }
    public Item(int id, int amount) { this.id = id; this.amount = amount; }
    @Override public int getId() { return id; }
    public int getAmount() { return amount; }
    public void setAmount(int amount) { this.amount = amount; }
    public String getName() { return oracle.W.itemName(id); }
}
