package core.game.world.map.build;
import core.game.world.map.zone.ZoneBorders;
import oracle.W;
import org.json.simple.JSONArray;
/** Adapter: each create answers the next declared region base ("regions": [x, y]). */
public final class DynamicRegion {
    private final int x, y;
    private DynamicRegion(int x, int y) { this.x = x; this.y = y; }
    public static DynamicRegion create(int id) {
        W.emit("dynamicRegion", id);
        JSONArray base = (JSONArray) W.next("regions");
        return new DynamicRegion(((Number) base.get(0)).intValue(), ((Number) base.get(1)).intValue());
    }
    public ZoneBorders getBorders() { return new ZoneBorders(x, y, x + 63, y + 63); }
    public int getId() { return (x >> 6) << 8 | (y >> 6); }
}
