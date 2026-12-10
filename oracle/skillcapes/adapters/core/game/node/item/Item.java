package core.game.node.item;
import core.game.node.Node;
/** Adapter: an id, an amount and the slot a container gave it. */
public class Item extends Node {
    private final int amount;
    private int slot = -1;
    public Item(int id) { this(id, 1); }
    public Item(int id, int amount) { super(id); this.amount = amount; }
    public int getAmount() { return amount; }
    public int getSlot() { return slot; }
    public void setSlot(int slot) { this.slot = slot; }
}
