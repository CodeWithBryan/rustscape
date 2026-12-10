package core.game.node;
/** Adapter: a node is its id. */
public class Node {
    protected final int id;
    public Node(int id) { this.id = id; }
    public int getId() { return id; }
}
