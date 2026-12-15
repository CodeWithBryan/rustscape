package core.game.node.scenery;

import core.game.node.Node;
import core.game.world.map.Location;

/** Adapter: a scenery's id and tile (the declared world's). */
public class Scenery extends Node {
    public Scenery(int id, Location location) {
        super(id, location);
    }
}
