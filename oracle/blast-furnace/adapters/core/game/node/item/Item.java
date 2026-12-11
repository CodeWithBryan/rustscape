package core.game.node.item;

import core.game.node.Node;

/** Adapter: an item's id, amount and slot. */
public class Item extends Node {
    private final int amount;
    public int slot = -1;

    public Item(int id) {
        this(id, 1);
    }

    public Item(int id, int amount) {
        super(id, null);
        this.amount = amount;
    }

    public int getAmount() {
        return amount;
    }
}
