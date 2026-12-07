package core.game.world.map;
import core.game.node.scenery.Scenery;
import oracle.W;
/** Adapter: the placed object at a tile. */
public final class RegionManager {
    /** Direction.canMove's clipping read: never driven. */
    public static int getClippingFlag(int z, int x, int y) { throw new IllegalStateException("not driven"); }
    public static Scenery getObject(Location location) {
        Scenery object = W.objectAt(location);
        W.emit("objectAt", W.loc(location), object == null ? null : object.serial);
        return object;
    }
}
