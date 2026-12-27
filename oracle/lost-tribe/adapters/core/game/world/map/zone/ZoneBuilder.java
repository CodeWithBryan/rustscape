package core.game.world.map.zone;

import oracle.W;

/** Adapter: ZoneBuilder.configure(zone): recorded "zoneConfigure", then the zone's configure. Not a port. */
public final class ZoneBuilder {
    public static void configure(MapZone zone) { W.emit("zoneConfigure", zone.name); W.zone = zone; zone.configure(); }
}
