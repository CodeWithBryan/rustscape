package core.game.world.map;
/** Adapter: a position, with Location.kt's regionId, isInRegion, withinDistance and getDistance (rewritten in Java). */
public final class Location {
    private final int x, y, z;
    public Location(int x, int y, int z) { this.x = x; this.y = y; this.z = z; }
    public static Location create(int x, int y, int z) { return new Location(x, y, z); }
    public int getX() { return x; }
    public int getY() { return y; }
    public int getZ() { return z; }
    public int getRegionId() { return x >> 6 << 8 | (y >> 6); }
    public boolean isInRegion(int region) { return getRegionId() == region; }
    public boolean withinDistance(Location other, int dist) {
        if (other.z != z) return false;
        return getDistance(this, other) <= dist;
    }
    public static double getDistance(Location first, Location second) {
        int xDiff = first.x - second.x;
        int yDiff = first.y - second.y;
        return Math.sqrt((double) (xDiff * xDiff + yDiff * yDiff));
    }
}
