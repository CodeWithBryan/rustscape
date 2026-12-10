package core.game.world.map;
import org.json.simple.JSONArray;
public final class Location {
    public final int x, y, z;
    public Location(int x, int y) { this(x, y, 0); }
    public Location(int x, int y, int z) { this.x = x; this.y = y; this.z = z; }
    @SuppressWarnings("unchecked")
    public JSONArray list() { JSONArray a = new JSONArray(); a.add(x); a.add(y); a.add(z); return a; }
}
