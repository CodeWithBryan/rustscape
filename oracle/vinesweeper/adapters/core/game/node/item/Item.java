package core.game.node.item;

import core.game.node.Node;
import oracle.W;

/** Adapter: an item's id and amount; its name is the declared one. */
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

    public String getName() {
        return W.name(id);
    }
}
