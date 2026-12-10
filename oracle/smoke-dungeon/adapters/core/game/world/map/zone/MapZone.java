package core.game.world.map.zone;

import core.game.node.entity.Entity;
import oracle.W;

/** Adapter: the base members SmokeDungeon reaches; register records the borders. */
public abstract class MapZone {
    public MapZone(String name, boolean overlappable) { }
    public boolean enter(Entity e) { return true; }
    public boolean leave(Entity e, boolean logout) { return true; }
    public void register(ZoneBorders borders) { W.emit("register", borders.x1, borders.y1, borders.x2, borders.y2); }
    public abstract void configure();
}
