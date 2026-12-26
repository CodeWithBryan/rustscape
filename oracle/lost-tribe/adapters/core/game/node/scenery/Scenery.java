package core.game.node.scenery;

/** Adapter: a scenery node of the case ([id, x, y, z, direction]). Not a port. */
public class Scenery extends core.game.node.Node {
    public Scenery(int id, core.game.world.map.Location at, core.game.world.map.Direction d) { this.id = id; location = at; direction = d; }
}
