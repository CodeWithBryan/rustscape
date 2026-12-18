package core.game.node.scenery;

import core.game.world.map.Location;

/** Adapter: a scenery of the case: its id and tile. */
public class Scenery extends core.game.node.Node {
    public Scenery(int id, Location location) {
        super(id, location);
    }
}
