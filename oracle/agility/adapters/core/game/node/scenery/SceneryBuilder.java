package core.game.node.scenery;
// replace(remove, construct) and replace(remove, construct, restoreTicks) are recorded and answered true.
public final class SceneryBuilder {
    public static boolean replace(Scenery remove, Scenery construct) { return record(remove, construct, null); }
    public static boolean replace(Scenery remove, Scenery construct, int restoreTicks) { return record(remove, construct, restoreTicks); }
    private static boolean record(Scenery remove, Scenery construct, Integer ticks) {
        oracle.W.emit("replace", remove.getId(), oracle.W.loc(remove.getLocation()), construct.getId(), construct.getRotation(),
                construct.getType(), oracle.W.loc(construct.getLocation()), ticks);
        return true;
    }
}
