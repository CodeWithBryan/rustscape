package core.game.world.map;
/** Adapter: three coordinates, create and the original's equals (x, y and z); transform compiles only. */
public final class Location {
    public static Location create(int x, int y, int z) { return new Location(x, y, z); }
    @Override public boolean equals(Object o) {
        if (!(o instanceof Location)) return false;
        Location l = (Location) o;
        return l.x == x && l.y == y && l.z == z;
    }
    @Override public int hashCode() { return (z << 30) | (x << 15) | y; }
    public Location transform(int dx, int dy, int dz) { throw new UnsupportedOperationException("not modelled"); }
    private final int x, y, z;
    public Location(int x, int y, int z) { this.x = x; this.y = y; this.z = z; }
    public int getX() { return x; }
    public int getY() { return y; }
    public int getZ() { return z; }
    /** The original's regionId: x shr 6 shl 8 or (y shr 6). */
    public int getRegionId() { return x >> 6 << 8 | (y >> 6); }
}
