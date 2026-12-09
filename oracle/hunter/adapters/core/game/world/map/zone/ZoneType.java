package core.game.world.map.zone;
/** Adapter: the zone type PuroPuroPlugin sets (the original's id). */
public enum ZoneType {
    SAFE(1);
    private final int id;
    ZoneType(int id) { this.id = id; }
    public int getId() { return id; }
}
