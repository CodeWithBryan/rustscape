package core.game.world.map.zone;

/** Adapter: the four corners. */
public final class ZoneBorders {
    public final int southWestX, southWestY, northEastX, northEastY;

    public ZoneBorders(int southWestX, int southWestY, int northEastX, int northEastY) {
        this.southWestX = southWestX;
        this.southWestY = southWestY;
        this.northEastX = northEastX;
        this.northEastY = northEastY;
    }
}
