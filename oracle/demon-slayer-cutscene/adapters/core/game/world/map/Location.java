package core.game.world.map;
/** Adapter: three coordinates (the plane normalised as Location.kt's constructor does; the 15-bit packing is not
 * modelled), create, equals and Location.kt's transform(dx, dy, dz) and getDistance(other), transcribed. */
public final class Location {
    private final int x, y, z;
    public Location(int x, int y, int z) { this.x = x; this.y = y; this.z = (z % 4 + 4) % 4; }
    public static Location create(int x, int y, int z) { return new Location(x, y, z); }
    @Override public boolean equals(Object o) {
        if (!(o instanceof Location)) return false;
        Location l = (Location) o;
        return l.x == x && l.y == y && l.z == z;
    }
    @Override public int hashCode() { return (z << 30) | (x << 15) | y; }
    public Location transform(int diffX, int diffY, int z) { return new Location(x + diffX, y + diffY, (this.z + z) % 4); }
    public double getDistance(Location other) {
        int xDiff = x - other.x;
        int yDiff = y - other.y;
        return Math.sqrt((double) (xDiff * xDiff + yDiff * yDiff));
    }
    public int getX() { return x; }
    public int getY() { return y; }
    public int getZ() { return z; }
}
