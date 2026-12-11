package core.game.world.map;
/** Adapter: Location's coordinates, create, transform and equality (x, y, z), as the original's. */
public final class Location {
    private final int x, y, z;
    public Location(int x, int y, int z) { this.x = x; this.y = y; this.z = z; }
    public static Location create(int x, int y, int z) { return new Location(x, y, z); }
    public Location transform(int diffX, int diffY, int diffZ) { return new Location(x + diffX, y + diffY, z + diffZ); }
    public int getX() { return x; }
    public int getY() { return y; }
    public int getZ() { return z; }
    @Override public boolean equals(Object other) {
        if (!(other instanceof Location)) return false;
        Location l = (Location) other;
        return l.x == x && l.y == y && l.z == z;
    }
    @Override public int hashCode() { return z << 30 | x << 15 | y; }
    @Override public String toString() { return "[" + x + ", " + y + ", " + z + "]"; }
}
