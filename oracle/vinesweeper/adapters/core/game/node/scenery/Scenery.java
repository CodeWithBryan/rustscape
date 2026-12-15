package core.game.node.scenery;

import core.game.interaction.DestinationFlag;
import core.game.node.Node;
import core.game.world.map.Location;

/** Adapter: a scenery's id and tile; transform keeps the tile. */
public class Scenery extends Node {
    public Scenery(int id, Location location) {
        super(id, location);
    }

    public Scenery transform(int id) {
        return new Scenery(id, getLocation());
    }

    public DestinationFlag getDestinationFlag() {
        return DestinationFlag.OBJECT;
    }
}
