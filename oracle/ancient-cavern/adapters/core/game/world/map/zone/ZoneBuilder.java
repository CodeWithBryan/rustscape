package core.game.world.map.zone;

/** Adapter: configure(zone) is recorded and runs the zone's configure(). */
public final class ZoneBuilder {
    public static void configure(MapZone zone) {
        oracle.W.emit("zone_configure", zone.getName());
        zone.configure();
    }

    private ZoneBuilder() {}
}
