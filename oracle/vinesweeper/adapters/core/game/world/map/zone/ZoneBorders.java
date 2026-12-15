package core.game.world.map.zone;

import core.game.world.map.Location;

/** Adapter: forRegion and insideBorder are the original's bodies (no plane, no exceptions). */
public class ZoneBorders {
    private final int southWestX, southWestY, northEastX, northEastY;

    public ZoneBorders(int x1, int y1, int x2, int y2) {
        southWestX = x1;
        southWestY = y1;
        northEastX = x2;
        northEastY = y2;
    }

    public static ZoneBorders forRegion(int regionId) {
        int baseX = ((regionId >> 8) & 0xFF) << 6;
        int baseY = (regionId & 0xFF) << 6;
        int size = 64 - 1;
        return new ZoneBorders(baseX, baseY, baseX + size, baseY + size);
    }

    public boolean insideBorder(Location l) {
        return southWestX <= l.getX() && southWestY <= l.getY() && northEastX >= l.getX() && northEastY >= l.getY();
    }
}
