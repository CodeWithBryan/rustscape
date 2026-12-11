package core.game.node.scenery;
import oracle.W;
/** Adapter: replace recorded. */
public final class SceneryBuilder {
    public static boolean replace(Scenery remove, Scenery construct, int restoreTicks) {
        W.emit("replace", remove.json(), construct.json(), restoreTicks);
        return true;
    }
}
