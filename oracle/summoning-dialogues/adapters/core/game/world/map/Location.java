package core.game.world.map;
import org.json.simple.JSONArray;
public final class Location {
    public final int x, y, z;
    public Location(int x, int y) { this(x, y, 0); }
    public Location(int x, int y, int z) { this.x = x; this.y = y; this.z = z; }
    public int getX() { return x; }
    public int getY() { return y; }
    /** Location.transform(dir, steps), copied. */
    public Location transform(Direction dir, int steps) { return new Location(x + dir.getStepX() * steps, y + dir.getStepY() * steps, z); }
    /** Location.getDistance(first, second), copied: x and y only. */
    public double getDistance(Location other) {
        int xDiff = x - other.x;
        int yDiff = y - other.y;
        return Math.sqrt((double) (xDiff * xDiff + yDiff * yDiff));
    }
    @SuppressWarnings("unchecked")
    public JSONArray list() { JSONArray a = new JSONArray(); a.add(x); a.add(y); a.add(z); return a; }
}
