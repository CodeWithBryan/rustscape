package core.game.world.map;

/** Adapter: Location's coordinates, equality, regionId and withinDistance (the original Location.kt's bodies). Not a port. */
public class Location extends core.game.node.Node {
    private final int x, y, z;
    public Location(int x, int y, int z) { this.x = x; this.y = y; this.z = z; location = this; }
    public static Location create(int x, int y, int z) { return new Location(x, y, z); }
    public int getX() { return x; }
    public int getY() { return y; }
    public int getZ() { return z; }
    public Location transform(int dx, int dy, int dz) { return new Location(x + dx, y + dy, z + dz); }
    public int getRegionId() { return x >> 6 << 8 | (y >> 6); }
    public boolean withinDistance(Location other, int dist) {
        if (other.z != z) return false;
        int dx = x - other.x, dy = y - other.y;
        return Math.sqrt((double) (dx * dx + dy * dy)) <= dist;
    }
    @Override public boolean equals(Object o) { if (!(o instanceof Location)) return false; Location l = (Location) o; return l.x == x && l.y == y && l.z == z; }
    @Override public int hashCode() { return z << 30 | x << 15 | y; }
    @Override public Location getLocation() { return this; }
}
