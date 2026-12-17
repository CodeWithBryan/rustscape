package core.game.world.map.zone;

import oracle.W;

/** Adapter: configure(zone) records the call and runs zone.configure() (its zone registry is not covered here). */
public final class ZoneBuilder {
    public static void configure(MapZone zone) {
        W.emit("ZoneBuilder.configure");
        zone.configure();
    }
}
