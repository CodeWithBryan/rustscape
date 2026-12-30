package core.game.world.map;
import core.game.node.scenery.Scenery;
/** Adapter: getObject is recorded; the case's "object" (an id, absent or null: none) answers. */
public final class RegionManager {
    public static Scenery getObject(Location l) {
        oracle.W.emit("getObject", l.getX(), l.getY(), l.getZ());
        Object id = oracle.W.state.get("object");
        return id == null ? null : new Scenery(((Number) id).intValue(), l);
    }
}
