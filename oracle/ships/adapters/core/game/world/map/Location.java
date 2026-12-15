package core.game.world.map;
/** Adapter: three coordinates, with Location.kt's getDistance body. */
public final class Location {
    private final int x, y, z;
    public Location(int x, int y, int z) { this.x = x; this.y = y; this.z = z; }
    public Location(int x, int y) { this(x, y, 0); }
    public static Location create(int x, int y, int z) { return new Location(x, y, z); }
    public int getX() { return x; }
    public int getY() { return y; }
    public int getZ() { return z; }
    public double getDistance(Location other) {
        int xDiff = x - other.x;
        int yDiff = y - other.y;
        return Math.sqrt((double) (xDiff * xDiff + yDiff * yDiff));
    }
}
