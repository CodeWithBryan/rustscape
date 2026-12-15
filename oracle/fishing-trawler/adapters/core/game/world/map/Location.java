package core.game.world.map;

/** Adapter: a tile with Location's create, transform and equality (by coordinates). */
public class Location extends core.game.node.Node {
    private final int x, y, z;
    public Location(int x, int y, int z) { this.x = x; this.y = y; this.z = z; }
    public static Location create(int x, int y, int z) { return new Location(x, y, z); }
    public static Location create(int x, int y) { return new Location(x, y, 0); }
    public static Location create(Location l) { return new Location(l.x, l.y, l.z); }
    public Location transform(int dx, int dy, int dz) { return new Location(x + dx, y + dy, (z + dz) % 4); }
    public int getX() { return x; }
    public int getY() { return y; }
    public int getZ() { return z; }
    @Override public int getId() { return 0; }
    @Override public Location getLocation() { return this; }
    @Override public boolean equals(Object o) {
        return o instanceof Location && ((Location) o).x == x && ((Location) o).y == y && ((Location) o).z == z;
    }
    @Override public int hashCode() { return (z << 30) | (x << 15) | y; }
}
