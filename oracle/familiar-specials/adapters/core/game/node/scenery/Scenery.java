package core.game.node.scenery;
import core.game.node.Node;
// A scenery object: its id and name from the case.
public class Scenery extends Node {
    private final int id; private final String name;
    public Scenery(int id, String name, core.game.world.map.Location l) { this.id = id; this.name = name; this.location = l; this.key = "o"; }
    public Scenery(int id, core.game.world.map.Location l) { this(id, "", l); }
    // Node.getFaceLocation(fromLoc) of a 1x1 node (the original's formula).
    public core.game.world.map.Location getFaceLocation(core.game.world.map.Location fromLoc) {
        double cx = location.getX(), cy = location.getY();
        double ex = cx + -(fromLoc.getX() - cx), ey = cy + -(fromLoc.getY() - cy);
        return core.game.world.map.Location.create((int) ex, (int) ey, fromLoc.getZ());
    }
    public int getId() { return id; }
    public String getName() { return name; }
}
