package core.game.world.map;
import core.game.node.scenery.Scenery;
/** Adapter: getObject records the tile and answers the case's declared object id there ("object": null for none). */
public final class RegionManager {
    public static Scenery getObject(Location l) {
        oracle.W.emit("getObject", l.getX(), l.getY(), l.getZ());
        Object id = oracle.W.state.get("object");
        return id == null ? null : new Scenery(((Number) id).intValue(), l);
    }
}
