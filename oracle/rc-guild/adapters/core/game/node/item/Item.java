package core.game.node.item;

import core.game.node.Node;
import oracle.W;

/** Adapter: an item's id, amount and slot; its definition's examine is the declared one. */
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

    public Definition getDefinition() {
        return new Definition(id);
    }

    public static final class Definition {
        private final int id;

        Definition(int id) {
            this.id = id;
        }

        public String getExamine() {
            return W.examine(id);
        }
    }
}
