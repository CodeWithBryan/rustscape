package core.game.world.map;
import org.json.simple.JSONArray;
/** Adapter: the coordinates, equality, transform and withinDistance (Euclidean on one plane, as Location.kt). */
public final class Location {
    private final int x, y, z;
    public Location(int x, int y, int z) { this.x = x; this.y = y; this.z = z; }
    public static Location create(int x, int y, int z) { return new Location(x, y, z); }
    public int getX() { return x; }
    public int getY() { return y; }
    public int getZ() { return z; }
    public Location transform(int dx, int dy, int dz) { return new Location(x + dx, y + dy, z + dz); }
    public boolean withinDistance(Location other, int dist) {
        if (other.z != z) return false;
        int xd = x - other.x, yd = y - other.y;
        return Math.sqrt((double) (xd * xd + yd * yd)) <= dist;
    }
    @Override public boolean equals(Object o) {
        return o instanceof Location && ((Location) o).x == x && ((Location) o).y == y && ((Location) o).z == z;
    }
    @Override public int hashCode() { return (z << 28) | (x << 14) | y; }
    public JSONArray json() { return oracle.W.ints(x, y, z); }
    public static Location of(Object json) {
        JSONArray a = (JSONArray) json;
        return new Location(((Number) a.get(0)).intValue(), ((Number) a.get(1)).intValue(), ((Number) a.get(2)).intValue());
    }
}
