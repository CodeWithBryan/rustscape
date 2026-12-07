package core.game.world.map;

/** Adapter: Location's coordinate members (Location.kt's getters, the same arithmetic). */
public final class Location extends core.game.node.Node {
    private final int x, y, z;
    public Location(int x, int y, int z) { this.x = x; this.y = y; this.z = z; }
    public static Location create(int x, int y, int z) { return new Location(x, y, z); }
    public static Location create(int x, int y) { return new Location(x, y, 0); }
    @Override public Location getLocation() { return this; }
    public int getX() { return x; }
    public int getY() { return y; }
    public int getZ() { return z; }
    public int getRegionId() { return x >> 6 << 8 | (y >> 6); }
    public int getLocalX() { return x & 63; }
    public int getLocalY() { return y & 63; }
    public int getChunkX() { return getLocalX() >> 3; }
    public int getChunkY() { return getLocalY() >> 3; }
    public int getChunkOffsetX() { return getLocalX() & 7; }
    public int getChunkOffsetY() { return getLocalY() & 7; }
    public boolean isInRegion(int region) { return getRegionId() == region; }
    public Location transform(int dx, int dy, int dz) { return new Location(x + dx, y + dy, (z + dz) % 4); }
    public Region getRegion() { return RegionManager.forId(getRegionId()); }
    @SuppressWarnings("unchecked")
    public org.json.simple.JSONArray json() {
        org.json.simple.JSONArray a = new org.json.simple.JSONArray();
        a.add((long) x); a.add((long) y); a.add((long) z);
        return a;
    }
}
