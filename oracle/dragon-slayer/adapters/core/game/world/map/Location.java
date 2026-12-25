package core.game.world.map;
/**
 * Adapter: Location's coordinates, create, equality and the distance members this content calls, as the original
 * Location.kt's text (withinDistance's default MapDistance.RENDERING, 15).
 */
public final class Location {
    private final int x, y, z;
    public Location(int x, int y, int z) { this.x = x; this.y = y; this.z = z; }
    public static Location create(int x, int y, int z) { return new Location(x, y, z); }
    public int getX() { return x; }
    public int getY() { return y; }
    public int getZ() { return z; }
    public static double getDistance(Location first, Location second) {
        int xDiff = first.x - second.x;
        int yDiff = first.y - second.y;
        return Math.sqrt((double) (xDiff * xDiff + yDiff * yDiff));
    }
    public double getDistance(Location other) { return getDistance(this, other); }
    public boolean withinDistance(Location other) { return withinDistance(other, 15); }
    public boolean withinDistance(Location other, int dist) {
        if (other.z != z) return false;
        return getDistance(this, other) <= dist;
    }
    public boolean withinMaxnormDistance(Location other, int dist) {
        return other.z != z ? false : Math.max(Math.abs(other.x - x), Math.abs(other.y - y)) <= dist;
    }
    public Location transform(int diffX, int diffY, int z) { return new Location(x + diffX, y + diffY, (this.z + z) % 4); }
    @Override public boolean equals(Object other) {
        if (!(other instanceof Location)) return false;
        Location l = (Location) other;
        return l.x == x && l.y == y && l.z == z;
    }
    @Override public int hashCode() { return z << 30 | x << 15 | y; }
}
