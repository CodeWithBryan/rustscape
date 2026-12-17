package core.game.world.map;

import oracle.W;

/** Adapter: a tile with Location's create, transform, region id, local coordinates, isNextTo and withinDistance. */
public class Location extends core.game.node.Node {
    private final int x, y, z;
    public Location(int x, int y, int z) { this.x = x; this.y = y; this.z = z; this.location = null; }
    public Location(int x, int y) { this(x, y, 0); }
    public static Location create(int x, int y, int z) { return new Location(x, y, z); }
    public static Location create(int x, int y) { return new Location(x, y, 0); }
    public Location transform(int dx, int dy, int dz) { return new Location(x + dx, y + dy, (z + dz) % 4); }
    public int getX() { return x; }
    public int getY() { return y; }
    public int getZ() { return z; }
    public int getLocalX() { return x & 63; }
    public int getLocalY() { return y & 63; }
    public int getRegionId() { return x >> 6 << 8 | (y >> 6); }
    public Region getRegion() { return RegionManager.forId(getRegionId()); }
    public boolean isNextTo(core.game.node.Node node) {
        Location l = node.getLocation();
        return l.y == y ? Math.abs(l.x - x) == 1 : l.x == x ? Math.abs(l.y - y) == 1 : false;
    }
    public boolean withinDistance(Location other, int dist) { return W.within(this, other, dist); }
    @Override public Location getLocation() { return this; }
    @Override public boolean equals(Object o) {
        return o instanceof Location && ((Location) o).x == x && ((Location) o).y == y && ((Location) o).z == z;
    }
    @Override public int hashCode() { return (z << 30) | (x << 15) | y; }
}
