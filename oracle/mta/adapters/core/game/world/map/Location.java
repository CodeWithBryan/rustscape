package core.game.world.map;
/** Adapter: the members the arena uses, as Location.kt defines them. */
public final class Location {
    private final int x, y, z;
    public Location(int x, int y, int z) { this.x = x; this.y = y; this.z = z; }
    public Location(int x, int y) { this(x, y, 0); }
    public static Location create(int x, int y, int z) { return new Location(x, y, z); }
    public int getX() { return x; } public int getY() { return y; } public int getZ() { return z; }
    public int getLocalX() { return x & 63; } public int getLocalY() { return y & 63; }
    public Location transform(Location l) { return new Location(x + l.x, y + l.y, (z + l.z) % 4); }
    public Location transform(Direction dir, int steps) { return new Location(x + dir.getStepX() * steps, y + dir.getStepY() * steps, z); }
    public Location transform(Direction dir) { return transform(dir, 1); }
    @Override public boolean equals(Object o) { if (!(o instanceof Location)) return false; Location l = (Location) o; return l.x == x && l.y == y && l.z == z; }
    @Override public int hashCode() { return z << 30 | x << 15 | y; }
}
