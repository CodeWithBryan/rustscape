package core.game.world.map.zone;

/**
 * Adapter: the fields, getters and the four-corner constructor and forRegion
 * the content uses, spliced from the pinned ZoneBorders.
 */
public final class ZoneBorders {
    private final int southWestX;
    private final int southWestY;
    private final int northEastX;
    private final int northEastY;
    private int plane = 0;

    /* ZONE_BORDERS_CONSTRUCTOR */

    /* FOR_REGION */

    public int getSouthWestX() { return southWestX; }
    public int getSouthWestY() { return southWestY; }
    public int getNorthEastX() { return northEastX; }
    public int getNorthEastY() { return northEastY; }
    public int getPlane() { return plane; }
}
