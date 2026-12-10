package core.game.node.item;
import core.game.node.Node;
/** Adapter. */
public class Item extends Node {
    private int amount = 1;
    /** The slot a case declares (Node.index). */
    public int slot;
    public int getSlot() { return slot; }
    public Item(int id) { this.id = id; }
    public Item(int id, int amount) { this.id = id; this.amount = amount; }
    public int getAmount() { return amount; }
}
