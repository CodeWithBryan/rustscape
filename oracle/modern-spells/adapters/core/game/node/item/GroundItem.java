package core.game.node.item;
import core.game.world.map.Location;
import oracle.W;
/** Adapter: a ground item of the case ("ground": id, amount, charge, location); isActive is recorded and answered by the case. */
public class GroundItem extends Item {
    private final Location location;
    public GroundItem(int id, int amount, int charge, Location location) { super(id, amount, charge); this.location = location; }
    @Override public Location getLocation() { return location; }
    public boolean isActive() { W.emit("groundActive"); return W.flag("groundActive"); }
}
