package core.game.world.map;
import org.json.simple.JSONArray;
/** Adapter: coordinates, equality and creation as the original. */
public final class Location {
    private final int x, y, z;
    public Location(int x, int y, int z) { this.x = x; this.y = y; this.z = z; }
    public Location(int x, int y) { this(x, y, 0); }
    public static Location create(int x, int y, int z) { return new Location(x, y, z); }
    public int getX() { return x; }
    public int getY() { return y; }
    public int getZ() { return z; }
    @Override public boolean equals(Object o) {
        if (!(o instanceof Location)) return false;
        Location l = (Location) o;
        return l.x == x && l.y == y && l.z == z;
    }
    @Override public int hashCode() { return z << 30 | x << 15 | y; }
    public static Location getDelta(Location location, Location other) { return create(other.x - location.x, other.y - location.y, other.z - location.z); }
    public Location transform(int dx, int dy, int dz) { return new Location(x + dx, y + dy, z + dz); }
    public JSONArray json() { return oracle.W.loc(x, y, z); }
}
