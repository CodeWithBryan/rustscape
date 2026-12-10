package core.game.node.scenery;
import oracle.W;
/** Adapter: the two replace calls are recorded (the second with its restore ticks). */
public final class SceneryBuilder {
    public static boolean replace(Scenery remove, Scenery construct) {
        W.emit("replace", remove == null ? null : (Object) remove.getId(), construct == null ? null : (Object) construct.getId(), null);
        return true;
    }
    public static boolean replace(Scenery remove, Scenery construct, int restoreTicks) {
        W.emit("replace", remove == null ? null : (Object) remove.getId(), construct == null ? null : (Object) construct.getId(), restoreTicks);
        return true;
    }
}
