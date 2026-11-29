package core.game.node.scenery;
import core.game.node.Node;
/** Adapter: an id, read without a record. */
public final class Scenery extends Node {
    private final int id;
    public Scenery(int id) { this.id = id; }
    @Override public int getId() { return id; }
}
