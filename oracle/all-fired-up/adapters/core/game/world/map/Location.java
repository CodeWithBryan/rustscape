package core.game.world.map;

/** Adapter: a tile with Location's create, equality (by coordinates), withinDistance (Euclidean, same plane) and toString. */
public class Location extends core.game.node.Node {
    private final int x, y, z;
    public Location(int x, int y, int z) { this.x = x; this.y = y; this.z = z; }
    public static Location create(int x, int y, int z) { return new Location(x, y, z); }
    public int getX() { return x; }
    public int getY() { return y; }
    public int getZ() { return z; }
    @Override public int getId() { return 0; }
    @Override public Location getLocation() { return this; }
    public boolean withinDistance(Location other, int dist) {
        if (other.z != z) return false;
        return Math.sqrt(Math.pow(x - other.x, 2) + Math.pow(y - other.y, 2)) <= dist;
    }
    @Override public boolean equals(Object o) {
        return o instanceof Location && ((Location) o).x == x && ((Location) o).y == y && ((Location) o).z == z;
    }
    @Override public int hashCode() { return (z << 30) | (x << 15) | y; }
    @Override public String toString() { return "[" + x + ", " + y + ", " + z + "]"; }
}
