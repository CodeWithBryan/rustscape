package core.game.node.scenery;
import oracle.W;
/** Adapter: records the replacement (and its restore ticks) and puts the new id in the case's world. */
public final class SceneryBuilder {
    public static boolean replace(Scenery remove, Scenery construct) {
        W.emit("replace", remove.getId(), W.tile(remove.getLocation()), construct.getId());
        W.put(remove.getLocation(), construct.getId());
        return true;
    }
    public static boolean replace(Scenery remove, Scenery construct, int restoreTicks) {
        W.emit("replaceFor", remove.getId(), W.tile(remove.getLocation()), construct.getId(), restoreTicks);
        W.put(remove.getLocation(), construct.getId());
        return true;
    }
}
