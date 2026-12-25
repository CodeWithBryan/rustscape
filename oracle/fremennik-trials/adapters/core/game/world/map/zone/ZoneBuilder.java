package core.game.world.map.zone;

import oracle.W;

/** Adapter: ZoneBuilder.configure, recorded, then the zone's configure (as the original's). Not a port. */
public final class ZoneBuilder {
    public static void configure(MapZone zone) {
        W.emit("zoneConfigure", zone.getClass().getSimpleName());
        zone.configure();
    }
}
