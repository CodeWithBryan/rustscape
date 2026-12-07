package core.game.node.scenery;

public class Scenery extends core.game.node.Node {
    private final int id;
    public Scenery(int id) { this.id = id; }
    @Override public int getId() { return id; }
}
