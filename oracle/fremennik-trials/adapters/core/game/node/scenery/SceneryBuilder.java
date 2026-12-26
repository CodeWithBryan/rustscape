package core.game.node.scenery;

import oracle.W;

/** Adapter: SceneryBuilder.replace, recorded. Not a port. */
public final class SceneryBuilder {
    public static boolean replace(Scenery remove, Scenery construct) {
        W.emit("replaceScenery", W.name(remove), construct.getId());
        return true;
    }
}
