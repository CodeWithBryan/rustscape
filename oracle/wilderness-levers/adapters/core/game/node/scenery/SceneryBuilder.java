package core.game.node.scenery;
import oracle.W;
/** Adapter: records the timed replacement. */
public final class SceneryBuilder {
    public static boolean replace(Scenery remove, Scenery construct, int restoreTicks) {
        W.emit("replace", W.value(remove), construct.getId(), restoreTicks);
        return true;
    }
}
