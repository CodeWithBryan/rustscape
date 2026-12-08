package core.game.world.map;
import oracle.W;
// RegionManager.getObject(location): recorded; an object stands on the case's declared tiles.
public final class RegionManager {
    public static core.game.node.scenery.Scenery getObject(Location l) {
        W.emit("object_at", l.getX(), l.getY(), l.getZ());
        return W.objectAt(l) ? new core.game.node.scenery.Scenery(0, "", l) : null;
    }
}
