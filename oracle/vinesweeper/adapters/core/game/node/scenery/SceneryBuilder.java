package core.game.node.scenery;

import core.game.world.map.Location;
import oracle.W;

/** Adapter: replace recorded; the field's tile takes the new id when it holds the removed one. */
public final class SceneryBuilder {
    public static boolean replace(Scenery remove, Scenery construct) {
        Location l = remove.getLocation();
        Integer current = W.scenery(l.getX(), l.getY(), l.getZ());
        boolean ok = current != null && current == remove.getId();
        W.emit("replaceScenery", W.loc(l), remove.getId(), construct.getId(), ok);
        if (ok) W.setScenery(l.getX(), l.getY(), l.getZ(), construct.getId());
        return ok;
    }
}
