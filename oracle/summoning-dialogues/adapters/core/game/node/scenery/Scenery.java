package core.game.node.scenery;
public class Scenery extends core.game.node.Node {
    public Scenery(String key, int id) { super(key, id); }
    public Scenery transform(int id) { return new Scenery(key, id); }
}
