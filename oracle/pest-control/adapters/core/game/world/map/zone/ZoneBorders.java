package core.game.world.map.zone;

import org.json.simple.JSONArray;

/** Adapter: the corners (normalised as the original's constructor does) and insideBorder(x, y). */
public final class ZoneBorders {
    private final int southWestX, southWestY, northEastX, northEastY;
    public ZoneBorders(int x1, int y1, int x2, int y2) {
        this.southWestX = Math.min(x1, x2);
        this.southWestY = Math.min(y1, y2);
        this.northEastX = Math.max(x1, x2);
        this.northEastY = Math.max(y1, y2);
    }
    public boolean insideBorder(int x, int y) {
        return southWestX <= x && southWestY <= y && northEastX >= x && northEastY >= y;
    }
    @SuppressWarnings("unchecked")
    public JSONArray list() {
        JSONArray a = new JSONArray();
        a.add(southWestX); a.add(southWestY); a.add(northEastX); a.add(northEastY);
        return a;
    }
}
