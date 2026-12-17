package core.game.world.map;

/** Adapter: Location.kt's getDistance and withinDistance, transcribed (Kotlin Int arithmetic, then sqrt). */
public final class Location {
    private final int x, y, z;
    private Location(int x, int y, int z) { this.x = x; this.y = y; this.z = z; }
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
    public boolean withinDistance(Location other, int dist) {
        if (other.z != z) return false;
        return getDistance(this, other) <= dist;
    }
}
