package core.game.node.item;

import core.game.node.Node;

/** Adapter: an item's id, amount and slot. */
public class Item extends Node {
    private final int id, amount;
    private int slot = -1;
    public Item(int id) { this(id, 1); }
    public Item(int id, int amount) { this.id = id; this.amount = amount; }
    public Item(int id, int amount, int slot) { this(id, amount); this.slot = slot; }
    @Override public int getId() { return id; }
    public int getAmount() { return amount; }
    public int getSlot() { return slot; }
}
