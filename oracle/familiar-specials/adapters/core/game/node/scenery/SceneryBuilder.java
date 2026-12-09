package core.game.node.scenery;
import oracle.W;
// SceneryBuilder.add(object, ticks, items...): recorded with the object's id and tile and each item's id.
public final class SceneryBuilder {
    public static boolean add(Scenery object, int ticks, core.game.node.item.GroundItem... items) {
        org.json.simple.JSONArray ids = new org.json.simple.JSONArray();
        for (core.game.node.item.GroundItem i : items) ids.add(i.getId());
        W.emit("add_fire", object.getId(), object.getLocation().getX(), object.getLocation().getY(), object.getLocation().getZ(), ticks, ids);
        return true;
    }
}
