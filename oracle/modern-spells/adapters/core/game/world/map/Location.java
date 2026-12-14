package core.game.world.map;
import org.json.simple.JSONArray;
/** Adapter: a tile; withinMaxnormDistance, withinDistance, getDistance and transform are the original's formulas (Location.kt). */
public final class Location extends core.game.node.Node {
    private final int x, y, z;
    public Location(int x, int y, int z) { this.x = x; this.y = y; this.z = z; }
    public Location(int x, int y) { this(x, y, 0); }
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
    public static double getDistance(Location first, Location second) {
        int xDiff = first.x - second.x;
        int yDiff = first.y - second.y;
        return Math.sqrt((double) (xDiff * xDiff + yDiff * yDiff));
    }
    public double getDistance(Location other) { return getDistance(this, other); }
    public boolean withinDistance(Location other) { return withinDistance(other, 15); }
    public boolean withinDistance(Location other, int dist) {
        if (other.z != z) return false;
        return getDistance(this, other) <= dist;
    }
    /** transform(direction, steps), as Location.kt defines it (MTAListeners' destination). */
    public Location transform(Direction dir, int steps) { return new Location(x + dir.getStepX() * steps, y + dir.getStepY() * steps, z); }
    public Location transform(int diffX, int diffY, int z) { return new Location(x + diffX, y + diffY, (this.z + z) % 4); }
    @SuppressWarnings("unchecked")
    public JSONArray json() { JSONArray a = new JSONArray(); a.add(x); a.add(y); a.add(z); return a; }
}
