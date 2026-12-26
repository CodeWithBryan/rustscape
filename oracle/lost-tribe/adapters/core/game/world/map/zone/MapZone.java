package core.game.world.map.zone;

import oracle.W;

/** Adapter: MapZone's constructor, register (recorded "zoneRegister") and the default move (true). Not a port. */
public abstract class MapZone {
    public final String name;
    public MapZone(String name, boolean overlappable) { this.name = name; }
    public abstract void configure();
    public void register(ZoneBorders b) { W.emit("zoneRegister", name, b.a, b.b, b.c, b.d); }
    public boolean move(core.game.node.entity.Entity e, core.game.world.map.Location from, core.game.world.map.Location to) { return true; }
}
