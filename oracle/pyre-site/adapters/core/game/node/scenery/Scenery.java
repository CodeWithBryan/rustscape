package core.game.node.scenery;

import core.game.world.map.Direction;
import core.game.world.map.Location;

/** Adapter: Scenery(id, location, type, rotation) with the original's rotation and direction. Not a port. */
public class Scenery extends core.game.node.Node {
    private final int id, type, rotation;
    public Scenery(int id, Location location, int type, int rotation) {
        if (rotation < 0) rotation += 4;
        if (id < 1) type = 22;
        this.direction = Direction.get(rotation);
        this.id = id;
        this.location = location;
        this.type = type;
        this.rotation = rotation;
    }
    @Override public int getId() { return id; }
    public int getType() { return type; }
    public int getRotation() { return rotation; }
}
