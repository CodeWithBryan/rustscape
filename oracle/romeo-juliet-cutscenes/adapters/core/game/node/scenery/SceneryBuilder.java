package core.game.node.scenery;
/** Adapter: remove (the original's null check first) and replace are recorded; remove answers the case's
 * "removes" (absent: true). */
public final class SceneryBuilder {
    public static boolean remove(Scenery object) {
        if (object == null) return false;
        oracle.W.emit("sceneryRemove", object.getId(), oracle.W.label(object.getLocation()));
        return !Boolean.FALSE.equals(oracle.W.state.get("removes"));
    }
    public static boolean replace(Scenery remove, Scenery construct, int restoreTicks) {
        oracle.W.emit("sceneryReplace", remove.getId(), oracle.W.label(remove.getLocation()), construct.getId(), oracle.W.label(construct.getLocation()), restoreTicks);
        return true;
    }
}
