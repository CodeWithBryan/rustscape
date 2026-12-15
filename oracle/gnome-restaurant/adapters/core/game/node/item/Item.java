package core.game.node.item;
import core.game.node.Node;
import oracle.W;
/** Adapter: an item's id and amount; its name (ItemDefinition.getName) is the case's "itemNames", recorded. */
public class Item extends Node {
    private final int id, amount;
    public Item(int id) { this(id, 1); }
    public Item(int id, int amount) { this.id = id; this.amount = amount; }
    @Override public int getId() { return id; }
    public int getAmount() { return amount; }
    public String getName() { W.emit("itemName", id); return W.name("itemNames", id); }
}
