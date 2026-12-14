package core.game.world.map.zone;

/** Adapter: configure runs the zone's configure() (its borders recorded by register). */
public final class ZoneBuilder {
    public static void configure(MapZone zone) { zone.configure(); }
}
