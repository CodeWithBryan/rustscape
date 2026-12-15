package core.game.node.item;

import core.game.world.map.Location;

/** Adapter: a ground item by id and location. */
public class GroundItem extends Item {
    public GroundItem(int id, Location location) { super(id, location); }
}
