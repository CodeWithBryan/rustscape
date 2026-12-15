package core.game.node.scenery;
import oracle.W;
/** Adapter: records the scenery changes and keeps the case's world current. */
public final class SceneryBuilder {
    public static boolean replace(Scenery remove, Scenery construct) {
        W.emit("replace", remove.getId(), W.tile(remove.getLocation()), construct.getId());
        W.put(remove.getLocation(), construct.getId());
        return true;
    }
    public static boolean replace(Scenery remove, Scenery construct, int restore) {
        W.emit("replaceFor", remove.getId(), W.tile(remove.getLocation()), construct.getId(), restore);
        return true;
    }
    public static Scenery add(Scenery object, int ticks) {
        W.emit("addFor", object.getId(), W.tile(object.getLocation()), object.getType(), object.getRotation(), ticks);
        return object;
    }
    public static boolean remove(Scenery object) {
        W.emit("remove", object.getId(), W.tile(object.getLocation()));
        W.put(object.getLocation(), null);
        return true;
    }
    public static Scenery add(Scenery object) {
        W.emit("add", object.getId(), W.tile(object.getLocation()), object.getType(), object.getRotation());
        W.put(object.getLocation(), object.getId());
        return object;
    }
}
