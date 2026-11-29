package core.game.world.map;
import org.json.simple.JSONArray;
import oracle.W;
/** Adapter: coordinates; the player's location, its region and its distances answer from declared case state. */
public final class Location {
    public final int x, y, z;
    public Location(int x, int y, int z) { this.x = x; this.y = y; this.z = z; }
    public static Location create(int x, int y, int z) { return new Location(x, y, z); }
    public static Location ofPlayer() {
        JSONArray at = (JSONArray) W.state.get("at");
        return new Location(((Number) at.get(0)).intValue(), ((Number) at.get(1)).intValue(), ((Number) at.get(2)).intValue());
    }
    public int getX() { return x; }
    public int getY() { return y; }
    public int getZ() { return z; }
    public boolean isInRegion(int region) {
        W.emit("inRegion", region);
        return ((Number) W.state.get("region")).intValue() == region;
    }
    public boolean withinDistance(Location other, int dist) {
        W.emit("withinDistance", other.x, other.y, other.z, dist);
        return W.flag("near");
    }
}
