package core.game.world.map.zone;

import core.game.world.map.Location;

/** Adapter: the original's insideBorder for a border with plane 0, no zero-plane check and no exceptions. */
public class ZoneBorders {
    private final int southWestX, southWestY, northEastX, northEastY;
    private final int plane = 0;
    private final boolean zeroPlaneCheck = false;

    public ZoneBorders(int x1, int y1, int x2, int y2) {
        this.southWestX = x1;
        this.southWestY = y1;
        this.northEastX = x2;
        this.northEastY = y2;
    }

    public boolean insideBorder(Location location) {
        int x = location.getX(), y = location.getY(), z = location.getZ();
        if (zeroPlaneCheck ? z != plane : (plane != 0 && z != plane)) return false;
        return southWestX <= x && southWestY <= y && northEastX >= x && northEastY >= y;
    }
}
