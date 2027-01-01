package core.game.node.scenery;
/** Adapter: add and replace are recorded (a null object fails, as the originals' location read). */
public final class SceneryBuilder {
    public static boolean add(Scenery object) {
        if (object == null) throw new NullPointerException();
        oracle.W.emit("sceneryAdd", object.getId(), oracle.W.label(object.getLocation()));
        return true;
    }
    public static boolean replace(Scenery remove, Scenery construct) {
        if (remove == null || construct == null) throw new NullPointerException();
        oracle.W.emit("sceneryReplace", remove.getId(), construct.getId(), oracle.W.label(remove.getLocation()));
        return true;
    }
}
