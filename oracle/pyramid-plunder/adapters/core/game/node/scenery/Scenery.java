package core.game.node.scenery;
import core.cache.def.impl.SceneryDefinition;
import core.game.node.Node;
import core.game.world.map.Location;
/** Adapter: a scenery of the case (id and location); its definition answers the varbit id from the case. */
public final class Scenery extends Node {
    private final int id;
    private final Location location;
    public Scenery(int id, Location location) { this.id = id; this.location = location; }
    public int getId() { return id; }
    @Override public Location getLocation() { return location; }
    public SceneryDefinition getDefinition() { return new SceneryDefinition(id); }
}
