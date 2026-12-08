package core.game.node.scenery;
import core.game.node.Node;
// A scenery object: its id and name from the case.
public class Scenery extends Node {
    private final int id; private final String name;
    public Scenery(int id, String name, core.game.world.map.Location l) { this.id = id; this.name = name; this.location = l; this.key = "o"; }
    public int getId() { return id; }
    public String getName() { return name; }
}
