package core.game.world.map;

/** Adapter: a tile. */
public class Location {
    private final int x, y, z;
    private Location(int x, int y, int z) { this.x = x; this.y = y; this.z = z; }
    public static Location create(int x, int y, int z) { return new Location(x, y, z); }
    public int getX() { return x; }
    public int getY() { return y; }
    public int getZ() { return z; }
}
