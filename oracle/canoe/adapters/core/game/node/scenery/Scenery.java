package core.game.node.scenery;

import core.cache.def.impl.SceneryDefinition;
import core.game.world.map.Location;

/** Adapter: a scenery of the case: its id, tile, type (10 when not given), rotation and definition. */
public class Scenery extends core.game.node.Node {
    private final int type;
    private final int rotation;

    public Scenery(int id, Location location) {
        this(id, location, 10, 0);
    }

    public Scenery(int id, Location location, int rotation) {
        this(id, location, 10, rotation);
    }

    public Scenery(int id, Location location, int type, int rotation) {
        super(id, location);
        this.type = type;
        this.rotation = rotation;
    }

    public int getType() {
        return type;
    }

    public int getRotation() {
        return rotation;
    }

    public SceneryDefinition getDefinition() {
        return new SceneryDefinition(id);
    }
}
