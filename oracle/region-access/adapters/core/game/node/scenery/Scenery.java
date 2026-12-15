package core.game.node.scenery;
import core.cache.def.impl.SceneryDefinition;
import core.game.node.Node;
import core.game.world.map.Location;
import oracle.W;
/** Adapter: a scenery's id, location, type and rotation (Scenery.java's constructors' defaults); transform keeps the rest. */
public class Scenery extends Node {
    private final int id;
    private final Location location;
    private final int type;
    private final int rotation;
    /** Scenery.charge: 1000 at construction. */
    private int charge = 1000;
    public Scenery(int id, Location location) { this(id, location, 10, 0); }
    public Scenery(int id, Location location, int rotation) { this(id, location, 10, rotation); }
    public Scenery(int id, Location location, int type, int rotation) { this.id = id; this.location = location; this.type = type; this.rotation = rotation; }
    @Override public int getId() { return id; }
    @Override public Location getLocation() { return location; }
    public int getType() { return type; }
    public int getRotation() { return rotation; }
    public SceneryDefinition getDefinition() { return SceneryDefinition.forId(id); }
    public Scenery transform(int id) { return new Scenery(id, location, type, rotation); }
    public int getCharge() { W.emit("getCharge", id); return charge; }
    public void setCharge(int charge) { W.emit("setCharge", id, charge); this.charge = charge; }
}
