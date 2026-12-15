package core.game.node.item;

import core.game.node.Node;

/** Adapter: id and amount; getNoteChange is the original's body over the definition's note id. */
public class Item extends Node {
    private final int id, amount;
    public Item(int id) { this(id, 1); }
    public Item(int id, int amount) { this.id = id; this.amount = amount; }
    @Override public int getId() { return id; }
    public int getAmount() { return amount; }
    public core.cache.def.impl.ItemDefinition getDefinition() { return core.cache.def.impl.ItemDefinition.forId(id); }
    public int getNoteChange() {
        int noteId = getDefinition().getNoteId();
        if (noteId > -1) {
            return noteId;
        }
        return getId();
    }
}
