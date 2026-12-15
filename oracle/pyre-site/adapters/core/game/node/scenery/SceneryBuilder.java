package core.game.node.scenery;

import oracle.W;

/** Adapter: SceneryBuilder's add, replace and remove record the scenery. Not a port. */
public final class SceneryBuilder {
    public static Scenery add(Scenery s) {
        W.emit("sceneryAdd", s.getId(), W.loc(s.getLocation()), s.getType(), s.getRotation());
        return s;
    }
    public static boolean replace(Scenery remove, Scenery construct) {
        W.emit("sceneryReplace", remove.getId(), W.loc(remove.getLocation()), construct.getId(),
               W.loc(construct.getLocation()), construct.getType(), construct.getRotation());
        return true;
    }
    public static boolean remove(Scenery s) {
        W.emit("sceneryRemove", s.getId(), W.loc(s.getLocation()));
        return true;
    }
}
