package core.game.world.map;
import core.game.node.scenery.Scenery;
import oracle.W;
/** Adapter: the declared object at a tile, recorded. */
public final class RegionManager {
    public static Scenery getObject(Location l) {
        W.emit("getObject", W.tile(l));
        Integer id = W.object(l);
        return id == null ? null : new Scenery(id, l);
    }
}
