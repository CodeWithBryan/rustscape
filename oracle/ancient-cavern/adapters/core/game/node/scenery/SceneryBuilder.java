package core.game.node.scenery;

import oracle.W;

/** Adapter: remove(scenery) and add(scenery) are recorded (id, tile). */
public final class SceneryBuilder {
    public static boolean remove(Scenery object) {
        W.emit("scenery_remove", object.getId(), W.loc(object.getLocation()));
        return true;
    }

    public static Scenery add(Scenery object) {
        W.emit("scenery_add", object.getId(), W.loc(object.getLocation()));
        return object;
    }
}
