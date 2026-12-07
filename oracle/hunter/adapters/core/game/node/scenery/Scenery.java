package core.game.node.scenery;
import core.cache.def.impl.SceneryDefinition;
import core.game.world.map.Direction;
import core.game.world.map.Location;
import oracle.W;
/** Adapter: a scenery object with its serial in the case; placement is the recording world's. */
public class Scenery extends core.game.node.Node {
    public final int serial;
    private final int type;
    private final int rotation;
    public Scenery(int id, Location location) { this(id, location, 10, 0); }
    public Scenery(int id, Location location, int rotation) { this(id, location, 10, rotation); }
    public Scenery(int id, Location location, int type, int rotation) {
        super(null, location);
        this.id = id;
        this.type = type;
        this.rotation = rotation;
        this.direction = Direction.get(rotation);
        this.serial = W.nextScenery(this);
    }
    public int getType() { return type; }
    public int getRotation() { return rotation; }
    @Override public String getName() { return SceneryDefinition.forId(id).getName(); }
    @Override public boolean isActive() { W.emit("active", serial); return W.placed(this); }
    public Scenery transform(int id) { return new Scenery(id, location, type, rotation); }
}
