package core.game.world.map;

/** Adapter: Location's coordinates, create, transform, regionId, equality, withinDistance (Euclidean) and region. Not a port. */
public class Location extends core.game.node.Node {
    private final int x, y, z;
    public Location(int x, int y, int z) { this.x = x; this.y = y; this.z = z; location = this; }
    public Location(int x, int y) { this(x, y, 0); }
    public static Location create(int x, int y, int z) { return new Location(x, y, z); }
    public static Location create(int x, int y) { return new Location(x, y, 0); }
    public int getX() { return x; }
    public int getY() { return y; }
    public int getZ() { return z; }
    public int getRegionId() { return x >> 6 << 8 | (y >> 6); }
    public Location transform(int dx, int dy, int dz) { return new Location(x + dx, y + dy, z + dz); }
    @Override public Location getLocation() { return this; }
    public static double getDistance(Location first, Location second) {
        double xdiff = first.getX() - second.getX();
        double ydiff = first.getY() - second.getY();
        return Math.sqrt(xdiff * xdiff + ydiff * ydiff);
    }
    public boolean withinDistance(Location other, int dist) {
        if (other.z != z) return false;
        return getDistance(this, other) <= dist;
    }
    public Region getRegion() { return new Region(); }
    @Override public boolean equals(Object o) {
        return o instanceof Location && ((Location) o).x == x && ((Location) o).y == y && ((Location) o).z == z;
    }
    @Override public int hashCode() { return (z << 30) | (x << 15) | y; }
}
