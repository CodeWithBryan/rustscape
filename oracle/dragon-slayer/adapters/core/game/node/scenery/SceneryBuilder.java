package core.game.node.scenery;
import oracle.W;
/** Adapter: SceneryBuilder.replace, add and remove, recorded with each scenery (the region is not modelled). */
public final class SceneryBuilder {
    public static boolean replace(Scenery remove, Scenery construct) {
        W.emit("sceneryReplace", remove.who(), construct.who());
        return true;
    }
    public static Scenery add(Scenery object) {
        W.emit("sceneryAdd", object.who());
        return object;
    }
    public static boolean remove(Scenery object) {
        W.emit("sceneryRemove", object == null ? null : object.who());
        if (object == null) throw new NullPointerException();
        return true;
    }
}
