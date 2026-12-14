package core.game.world.map.zone;

/** Adapter: the corners as given. */
public final class ZoneBorders {
    public final int southWestX, southWestY, northEastX, northEastY;
    public ZoneBorders(int x1, int y1, int x2, int y2) { southWestX = x1; southWestY = y1; northEastX = x2; northEastY = y2; }
}
