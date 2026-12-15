package core.game.world.map;

/**
 * Adapter: the members of Location.kt the listener calls, with the original's bodies (transform by a direction and
 * by deltas with the plane (z + dz) % 4, Euclidean withinDistance on one plane with RENDERING (15) as its default,
 * equality by coordinates). Not a port.
 */
public class Location extends core.game.node.Node {
    private final int x, y, z;
    public Location(int x, int y, int z) { this.x = x; this.y = y; this.z = z; }
    public static Location create(int x, int y, int z) { return new Location(x, y, z); }
    public int getX() { return x; }
    public int getY() { return y; }
    public int getZ() { return z; }
    public Location transform(int dx, int dy, int dz) { return new Location(x + dx, y + dy, (z + dz) % 4); }
    public Location transform(Direction dir, int steps) {
        return new Location(x + dir.getStepX() * steps, y + dir.getStepY() * steps, z);
    }
    public Location transform(Direction dir) { return transform(dir, 1); }
    public boolean withinDistance(Location other, int dist) {
        if (other.z != z) return false;
        int dx = x - other.x, dy = y - other.y;
        return Math.sqrt((double) (dx * dx + dy * dy)) <= dist;
    }
    public boolean withinDistance(Location other) { return withinDistance(other, 15); }
    @Override public boolean equals(Object o) {
        if (!(o instanceof Location)) return false;
        Location l = (Location) o;
        return l.x == x && l.y == y && l.z == z;
    }
    @Override public int hashCode() { return (z << 28) | (x << 14) | y; }
}
