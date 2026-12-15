package core.game.world.map.zone;

import oracle.W;

/** Adapter: a named zone; register and unregister record the borders. */
public abstract class MapZone {
    private final String name;
    public MapZone(String name, boolean overlappable, ZoneRestriction... restrictions) { this.name = name; }
    public String getName() { return name; }
    public void register(ZoneBorders borders) { W.emit("zoneRegister", name, borders.list()); }
    public void unregister(ZoneBorders borders) { W.emit("zoneUnregister", name, borders.list()); }
    public void configure() { }
}
