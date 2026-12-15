package core.game.world.map;
/** Adapter: three coordinates, with the original's create, equals and withinDistance (Location.kt's bodies). */
public final class Location {
    private final int x, y, z;
    public Location(int x, int y, int z) { this.x = x; this.y = y; this.z = z; }
    public static Location create(int x, int y, int z) { return new Location(x, y, z); }
    public static Location create(int x, int y) { return new Location(x, y, 0); }
    public Location transform(int x, int y, int z) { return new Location(this.x + x, this.y + y, this.z + z); }
    public int getX() { return x; }
    public int getY() { return y; }
    public int getZ() { return z; }
    /** withinDistance(other, MapDistance.RENDERING.distance): 15. */
    public boolean withinDistance(Location other) { return withinDistance(other, 15); }
    public boolean withinDistance(Location other, int dist) {
        if (other.z != z) return false;
        return getDistance(this, other) <= dist;
    }
    public double getDistance(Location other) { return getDistance(this, other); }
    public static double getDistance(Location first, Location second) {
        int xDiff = first.x - second.x;
        int yDiff = first.y - second.y;
        return Math.sqrt((double) (xDiff * xDiff + yDiff * yDiff));
    }
    @Override public boolean equals(Object other) {
        if (!(other instanceof Location)) return false;
        Location loc = (Location) other;
        return loc.x == x && loc.y == y && loc.z == z;
    }
    @Override public int hashCode() { return z << 30 | x << 15 | y; }
}
