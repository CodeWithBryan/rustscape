package core.game.world.map.zone;

import core.game.node.entity.Entity;
import oracle.W;

/** Adapter: the base members DesertZone reaches; register records the borders and their exceptions. */
public abstract class MapZone {
    public MapZone(String name, boolean overlappable) { W.emit("MapZone", name, overlappable); }
    public boolean enter(Entity e) { return true; }
    public boolean leave(Entity e, boolean logout) { return true; }
    @SuppressWarnings("unchecked")
    public void register(ZoneBorders borders) {
        org.json.simple.JSONArray exceptions = new org.json.simple.JSONArray();
        for (ZoneBorders b : borders.exceptions) {
            org.json.simple.JSONArray row = new org.json.simple.JSONArray();
            row.add(b.x1); row.add(b.y1); row.add(b.x2); row.add(b.y2);
            exceptions.add(row);
        }
        W.emit("register", borders.x1, borders.y1, borders.x2, borders.y2, exceptions);
    }
    public abstract void configure();
}
