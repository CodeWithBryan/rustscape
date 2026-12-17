package core.game.node.scenery;

import oracle.W;

/** Adapter: replace records the pair and swaps them in the world. */
public final class SceneryBuilder {
    public static boolean replace(Scenery remove, Scenery construct) {
        W.emit("replace", remove, construct);
        W.objects.remove(remove);
        W.objects.add(construct);
        return true;
    }
}
