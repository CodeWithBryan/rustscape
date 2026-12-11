package core.game.node.item;
import core.game.node.Node;
import oracle.W;
public class Item extends Node {
    private int amount;
    public Item(int id) { this(id, 1); }
    public Item(int id, int amount) { super(id, null); this.amount = amount; }
    public int getAmount() { return amount; }
    public void setAmount(int amount) { this.amount = amount; }
    @Override public String getName() { return W.itemName(id); }
}
