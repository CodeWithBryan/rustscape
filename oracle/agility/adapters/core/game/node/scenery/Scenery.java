package core.game.node.scenery;
import core.game.world.map.Location;
// A scenery of the case: its id, location, type (10 when not given) and rotation (0 when not given) (Scenery's direction
// is Direction.get(rotation)); getCharge is the case's "charges" by location (else 1000), setCharge is recorded; the
// transforms are the original's.
public class Scenery extends core.game.node.Node {
    public Scenery(int id, Location location) { super(null, location); this.id = id; }
    private int rotation;
    private int type = 10;
    public Scenery(int id, Location location, int rotation) {
        this(id, location);
        this.rotation = rotation;
        this.direction = core.game.world.map.Direction.get(rotation);
    }
    public Scenery(int id, Location location, int type, int rotation) {
        this(id, location, rotation);
        this.type = type;
    }
    public int getRotation() { return rotation; }
    public int getType() { return type; }
    public Scenery transform(int id) { return new Scenery(id, location, type, rotation); }
    public Scenery transform(int id, int rotation, int type) { return new Scenery(id, location, type, rotation); }
    public int getCharge() {
        oracle.W.emit("charge", oracle.W.loc(location));
        Object all = oracle.W.state.get("charges");
        Object v = all == null ? null : ((org.json.simple.JSONObject) all).get(location.getX() + "," + location.getY() + "," + location.getZ());
        return v == null ? 1000 : ((Number) v).intValue();
    }
    public void setCharge(int charge) { oracle.W.emit("set_charge", oracle.W.loc(location), charge); }
}
