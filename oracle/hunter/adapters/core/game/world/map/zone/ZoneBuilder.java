package core.game.world.map.zone;
/** Adapter: the original's configure body (setUid of the name's hash, then configure()). */
public final class ZoneBuilder {
    public static void configure(MapZone zone) {
        zone.setUid(zone.getName().hashCode());
        zone.configure();
    }
}
