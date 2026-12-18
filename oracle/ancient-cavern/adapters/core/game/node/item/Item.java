package core.game.node.item;

/** Adapter: an item's id (the amount is never read). */
public class Item {
    private final int id;

    public Item(int id) {
        this.id = id;
    }

    public int getId() {
        return id;
    }
}
