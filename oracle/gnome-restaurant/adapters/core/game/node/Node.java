package core.game.node;
import core.game.node.item.Item;
/** Adapter: the node id and its cast to an item. */
public abstract class Node {
    public abstract int getId();
    public Item asItem() { return (Item) this; }
    public boolean isActive() { return true; }
}
