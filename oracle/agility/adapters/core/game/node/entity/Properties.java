package core.game.node.entity;
import core.game.world.map.Location;
// setTeleportLocation and getSpawnLocation are recorded.
public class Properties {
    private final Entity entity;
    public Properties(Entity entity) { this.entity = entity; }
    // Only for Kotlin's property syntax: no source reads it.
    public Location getTeleportLocation() { throw new IllegalStateException("getTeleportLocation is not read"); }
    // The NPC's spawn location, recorded.
    public Location getSpawnLocation() {
        oracle.W.emit("spawn_location", oracle.W.label(entity));
        return ((core.game.node.entity.npc.AbstractNPC) entity).spawn;
    }
    public void setTeleportLocation(Location location) {
        oracle.W.emit("teleport_location", oracle.W.label(entity), oracle.W.loc(location));
    }
}
