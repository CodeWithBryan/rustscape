package core.game.world.map;
/** Adapter: the members these classes call, with the original bodies of withinDistance, getDistance, transform and equals. */
public final class Location {
    private final int x, y, z;
    public Location(int x, int y, int z) { this.x = x; this.y = y; this.z = z; }
    public Location(int x, int y) { this(x, y, 0); }
    public static Location create(int x, int y, int z) { return new Location(x, y, z); }
    public int getX() { return x; }
    public int getY() { return y; }
    public int getZ() { return z; }
    public Location transform(int dx, int dy, int dz) { return new Location(x + dx, y + dy, z + dz); }
    public static double getDistance(Location first, Location second) {
        int xDiff = first.x - second.x, yDiff = first.y - second.y;
        return Math.sqrt((double) (xDiff * xDiff + yDiff * yDiff));
    }
    public boolean withinDistance(Location other) { return withinDistance(other, 15); }
    public boolean withinDistance(Location other, int dist) {
        if (other.z != z) return false;
        return getDistance(this, other) <= dist;
    }
    @Override public boolean equals(Object o) {
        if (!(o instanceof Location)) return false;
        Location l = (Location) o;
        return l.x == x && l.y == y && l.z == z;
    }
    @Override public int hashCode() { return z << 30 | x << 15 | y; }
}
