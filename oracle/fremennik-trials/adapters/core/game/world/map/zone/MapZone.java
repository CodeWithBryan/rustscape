package core.game.world.map.zone;

import core.game.node.entity.Entity;
import oracle.W;

/** Adapter: MapZone's name, register (recorded) and the base enter and leave (true). Not a port. */
public abstract class MapZone {
    private final String name;
    private final boolean overlappable;
    public MapZone(String name, boolean overlappable) { this.name = name; this.overlappable = overlappable; }
    public void register(ZoneBorders b) { W.emit("zoneRegister", name, overlappable, W.list(b.x1, b.y1, b.x2, b.y2, b.plane)); }
    public abstract void configure();
    public boolean enter(Entity e) { return true; }
    public boolean leave(Entity e, boolean logout) { return true; }
    public abstract Object fireEvent(String identifier, Object... args);
}
