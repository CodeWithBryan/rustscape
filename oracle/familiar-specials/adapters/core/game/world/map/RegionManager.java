package core.game.world.map;
import oracle.W;
// RegionManager.getObject(location): recorded; an object stands on the case's declared tiles ([x, y, z] or
// [x, y, z, id, name]; a bare tile is id 0 named "").
// getLocalEntities: the case's declared entities.
public final class RegionManager {
    public static boolean isTeleportPermitted(Location l) {
        W.emit("teleport_permitted", l.getX(), l.getY(), l.getZ());
        Object v = W.state.get("blocked");
        if (v == null) return true;
        for (Object o : (org.json.simple.JSONArray) v) {
            org.json.simple.JSONArray t = (org.json.simple.JSONArray) o;
            if (((Number) t.get(0)).intValue() == l.getX() && ((Number) t.get(1)).intValue() == l.getY() && ((Number) t.get(2)).intValue() == l.getZ()) return false;
        }
        return true;
    }
    public static core.game.node.scenery.Scenery getObject(Location l) {
        W.emit("object_at", l.getX(), l.getY(), l.getZ());
        org.json.simple.JSONArray row = W.objectRow(l);
        if (row == null) return null;
        return row.size() > 3 ? new core.game.node.scenery.Scenery(((Number) row.get(3)).intValue(), (String) row.get(4), l) : new core.game.node.scenery.Scenery(0, "", l);
    }
    // getLocalEntities(location, distance): recorded; the case's "local" keys, as a new mutable list.
    public static java.util.List<core.game.node.entity.Entity> getLocalEntities(Location l, int distance) {
        W.emit("local_entities", l.getX(), l.getY(), l.getZ(), distance);
        java.util.List<core.game.node.entity.Entity> out = new java.util.ArrayList<>();
        for (Object k : (org.json.simple.JSONArray) W.state.get("local")) out.add((core.game.node.entity.Entity) W.nodes.get((String) k));
        return out;
    }
}
