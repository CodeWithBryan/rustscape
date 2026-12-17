package core.game.world.map.zone;

/** ZoneBorders' corners as constructed. */
public class ZoneBorders {
    public final int southWestX, southWestY, northEastX, northEastY;
    public ZoneBorders(int x1, int y1, int x2, int y2) {
        southWestX = Math.min(x1, x2);
        southWestY = Math.min(y1, y2);
        northEastX = Math.max(x1, x2);
        northEastY = Math.max(y1, y2);
    }
}
