package core.game.world.map.zone;

/** Adapter: a zone over a region's borders. */
public final class RegionZone {
    private final MapZone zone;
    public RegionZone(MapZone zone, ZoneBorders borders) { this.zone = zone; }
    public String activity() { return zone.getName(); }
}
