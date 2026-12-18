package core.game.node.scenery;

import oracle.W;

/** Adapter: add(scenery, ticks) is recorded (id, tile, type, rotation, ticks) and answers the scenery. */
public final class SceneryBuilder {
    public static Scenery add(Scenery object, int ticks) {
        W.emit("scenery_add", object.getId(), W.loc(object.getLocation()), object.getType(), object.getRotation(), ticks);
        return object;
    }
}
