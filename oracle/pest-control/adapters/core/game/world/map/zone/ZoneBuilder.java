package core.game.world.map.zone;

import oracle.W;

/** Adapter: configure records the zone and runs its configure. */
public final class ZoneBuilder {
    public static void configure(MapZone zone) { W.emit("configureZone", zone.getName()); W.plugins.put(zone.getClass().getSimpleName(), zone); zone.configure(); }
}
