package core.game.world.map;
import org.json.simple.JSONArray;
/** Adapter: a tile; withinMaxnormDistance is the original's formula (Location.kt). */
public final class Location extends core.game.node.Node {
    private final int x, y, z;
    public Location(int x, int y, int z) { this.x = x; this.y = y; this.z = z; }
    public static Location create(int x, int y, int z) { return new Location(x, y, z); }
    public static Location of(Object json) {
        if (json == null) return null;
        JSONArray a = (JSONArray) json;
        return new Location(((Number) a.get(0)).intValue(), ((Number) a.get(1)).intValue(), ((Number) a.get(2)).intValue());
    }
    public int getX() { return x; }
    public int getY() { return y; }
    public int getZ() { return z; }
    @Override public int getId() { return 0; }
    @Override public Location getLocation() { return this; }
    public boolean withinMaxnormDistance(Location other, int dist) {
        return other.z != z ? false : Math.max(Math.abs(other.x - x), Math.abs(other.y - y)) <= dist;
    }
    @SuppressWarnings("unchecked")
    public JSONArray json() { JSONArray a = new JSONArray(); a.add(x); a.add(y); a.add(z); return a; }
}
