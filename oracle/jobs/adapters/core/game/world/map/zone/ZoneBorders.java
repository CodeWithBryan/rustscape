package core.game.world.map.zone;

import core.game.node.entity.Entity;

/** Adapter: ZoneBorders(swX, swY, neX, neY) and insideBorder's body for plane 0, no exceptions. Not a port. */
public class ZoneBorders {
    private final int southWestX, southWestY, northEastX, northEastY, plane = 0;
    private final boolean zeroPlaneCheck = false;
    public ZoneBorders(int x1, int y1, int x2, int y2) {
        southWestX = Math.min(x1, x2);
        southWestY = Math.min(y1, y2);
        northEastX = Math.max(x1, x2);
        northEastY = Math.max(y1, y2);
    }
    public boolean insideBorder(Entity e) {
        int x = e.x, y = e.y, z = e.z;
        if (zeroPlaneCheck ? z != plane : (plane != 0 && z != plane)) return false;
        return southWestX <= x && southWestY <= y && northEastX >= x && northEastY >= y;
    }
}
