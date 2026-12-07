package core.game.node.scenery;
import oracle.W;
/** Adapter: add places a new constructed copy, remove takes the object away; both are recorded. */
public final class SceneryBuilder {
    public static Scenery add(Scenery object) {
        Scenery constructed = new Scenery(object.getId(), object.getLocation(), object.getType(), object.getRotation());
        W.emit("addScenery", constructed.serial, object.serial, object.getId(), W.loc(object.getLocation()), object.getRotation());
        W.place(constructed);
        return constructed;
    }
    public static boolean remove(Scenery object) {
        if (object == null) return false;
        boolean removed = W.unplace(object);
        W.emit("removeScenery", object.serial, removed);
        return removed;
    }
}
