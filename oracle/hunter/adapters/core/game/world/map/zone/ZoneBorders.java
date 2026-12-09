package core.game.world.map.zone;
import org.json.simple.JSONArray;
/** Adapter: the borders' corners and plane, as given. */
public final class ZoneBorders {
    final int southWestX, southWestY, northEastX, northEastY, plane;
    public ZoneBorders(int x1, int y1, int x2, int y2) { this(x1, y1, x2, y2, 0); }
    public ZoneBorders(int x1, int y1, int x2, int y2, int plane) {
        this.southWestX = x1; this.southWestY = y1; this.northEastX = x2; this.northEastY = y2; this.plane = plane;
    }
    /** getRandomLoc(): its two unseeded new Random() draws are the case's "randomLoc", recorded with the borders. */
    public core.game.world.map.Location getRandomLoc() {
        oracle.W.emit("randomLoc", json());
        return oracle.W.location(oracle.W.state.get("randomLoc"));
    }
    @SuppressWarnings("unchecked")
    public JSONArray json() {
        JSONArray a = new JSONArray();
        a.add(southWestX); a.add(southWestY); a.add(northEastX); a.add(northEastY); a.add(plane);
        return a;
    }
}
