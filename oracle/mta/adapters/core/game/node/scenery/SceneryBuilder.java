package core.game.node.scenery;
import oracle.W;
public final class SceneryBuilder {
    public static boolean replace(Scenery remove, Scenery construct) { W.emit("replace", remove.tag, construct.getId(), -1); return true; }
    public static boolean replace(Scenery remove, Scenery construct, int restoreTicks) { W.emit("replace", remove.tag, construct.getId(), restoreTicks); return true; }
}
