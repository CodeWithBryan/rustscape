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
    public static Scenery getObject(Location location) {
        Scenery object = W.objectAt(location);
        W.emit("objectAt", W.loc(location), object == null ? null : object.serial);
        return object;
    }
}
