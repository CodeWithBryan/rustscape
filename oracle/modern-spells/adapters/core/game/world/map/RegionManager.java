package core.game.world.map;
import oracle.W;
/** Adapter: the teleport location is the case's ("teleportLocation"), recorded. */
public final class RegionManager {
    public static Location getTeleportLocation(Location location, int radius) {
        W.emit("teleportLocationNear", location.json(), radius);
        return Location.of(W.state.get("teleportNear"));
    }
    /** getLocalPlayers(location, distance): the case's "local" ids in order (0 is the caster), recorded. */
    public static java.util.List<core.game.node.entity.player.Player> getLocalPlayers(Location location, int distance) {
        W.emit("localPlayers", location.json(), distance);
        java.util.List<core.game.node.entity.player.Player> out = new java.util.ArrayList<>();
        for (Object o : W.array("local")) {
            int id = ((Number) o).intValue();
            out.add(id == 0 ? oracle.Oracle.player() : W.other(id));
        }
        return out;
    }
}
