package core.game.node.scenery;
import oracle.W;
public final class SceneryBuilder {
    public static boolean replace(Scenery remove, Scenery construct, int restoreTicks) {
        W.emit("replaceScenery", "@" + remove.key, construct.getId(), restoreTicks);
        return true;
    }
}
