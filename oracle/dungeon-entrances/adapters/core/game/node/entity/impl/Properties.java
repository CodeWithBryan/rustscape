package core.game.node.entity.impl;
import core.game.world.map.Location;
import oracle.W;
/** Adapter: the teleport location, recorded. */
public final class Properties {
    public void setTeleportLocation(Location location) { W.emit("setTeleportLocation", W.tile(location)); }
}
