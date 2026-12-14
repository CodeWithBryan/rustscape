package core.game.node;
import core.game.world.map.Location;
/** Adapter: the id, location and active flag the original reads. */
public abstract class Node {
    protected Location location;
    protected boolean active = true;
    public abstract int getId();
    public Location getLocation() { return location; }
    public void setLocation(Location location) { this.location = location; }
    public boolean isActive() { return active; }
    public void setActive(boolean active) { this.active = active; }
}
