package core.game.world.map;
import oracle.W;
/** Adapter: the teleport location is the case's ("teleportLocation"), recorded. */
public final class RegionManager {
    public static Location getTeleportLocation(Location location, int radius) {
        W.emit("teleportLocationNear", location.json(), radius);
        return Location.of(W.state.get("teleportNear"));
    }
}
