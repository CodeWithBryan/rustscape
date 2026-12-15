package core.game.node.scenery;
import core.game.node.Node;
/** Adapter: a scene object by id. */
public class Scenery extends Node {
    private final int id;
    public Scenery(int id) { this.id = id; }
    @Override public int getId() { return id; }
}
