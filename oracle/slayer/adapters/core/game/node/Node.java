package core.game.node;
/** Adapter: a node with an id. */
public abstract class Node {
    protected int id;
    public int getId() { return id; }
    public core.game.node.item.Item asItem() { return (core.game.node.item.Item) this; }
}
