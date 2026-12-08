package core.game.node.scenery;

/** Adapter: SceneryBuilder.replace and remove; this corpus places no scenery. */
public final class SceneryBuilder {
    public static boolean replace(Scenery remove, Scenery construct) { throw oracle.W.unreached("SceneryBuilder.replace"); }
    public static boolean remove(Scenery object) { throw oracle.W.unreached("SceneryBuilder.remove"); }
}
