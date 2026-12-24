package core.game.world.map;

/** Adapter: Location's coordinates and getDistance with the original's body (Euclidean, the plane ignored). Not a port. */
public class Location extends core.game.node.Node {
    private final int x, y, z;
    public Location(int x, int y, int z) { this.x = x; this.y = y; this.z = z; }
    public int getX() { return x; }
    public int getY() { return y; }
    public int getZ() { return z; }
    public double getDistance(Location other) {
        int xDiff = x - other.x, yDiff = y - other.y;
        return Math.sqrt((double) (xDiff * xDiff + yDiff * yDiff));
    }
}
