package core.game.world.map;
import org.json.simple.JSONArray;
/** Adapter: the coordinates and transform. */
public final class Location {
    private final int x, y, z;
    public Location(int x, int y, int z) { this.x = x; this.y = y; this.z = z; }
    public static Location create(int x, int y, int z) { return new Location(x, y, z); }
    public int getX() { return x; }
    public int getY() { return y; }
    public int getZ() { return z; }
    public Location transform(int dx, int dy, int dz) { return new Location(x + dx, y + dy, z + dz); }
    public JSONArray json() { return oracle.W.ints(x, y, z); }
}
