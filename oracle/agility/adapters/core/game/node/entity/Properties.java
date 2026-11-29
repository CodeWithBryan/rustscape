package core.game.node.entity;
import core.game.world.map.Location;
// setTeleportLocation is recorded.
public class Properties {
    private final Entity entity;
    public Properties(Entity entity) { this.entity = entity; }
    public void setTeleportLocation(Location location) {
        oracle.W.emit("teleport_location", oracle.W.label(entity), oracle.W.loc(location));
    }
}
