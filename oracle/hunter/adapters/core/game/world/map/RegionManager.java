package core.game.world.map;
import core.game.node.scenery.Scenery;
import oracle.W;
/** Adapter: the placed object at a tile. */
public final class RegionManager {
    /** The case's declared clipping flag ("clip"), recorded (ImplingClipper's read). */
    public static int getClippingFlag(int z, int x, int y) {
        int flag = W.number("clip");
        W.emit("clipping", z, x, y, flag);
        return flag;
    }
    /** getLocalPlayers(location, distance): the case's player when it declares "near", recorded. */
    public static java.util.List<core.game.node.entity.player.Player> getLocalPlayers(Location location, int distance) {
        W.emit("localPlayers", W.loc(location), distance);
        java.util.List<core.game.node.entity.player.Player> players = new java.util.ArrayList<>();
        if (W.flag("near")) players.add(W.player);
        return players;
    }
    public static Scenery getObject(Location location) {
        Scenery object = W.objectAt(location);
        W.emit("objectAt", W.loc(location), object == null ? null : object.serial);
        return object;
    }
}
