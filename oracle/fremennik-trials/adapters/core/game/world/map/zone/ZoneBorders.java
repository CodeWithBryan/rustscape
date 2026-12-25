package core.game.world.map.zone;

/** Adapter: zone borders (their corners and plane). Not a port. */
public final class ZoneBorders {
    public final int x1, y1, x2, y2, plane;
    public ZoneBorders(int x1, int y1, int x2, int y2) { this(x1, y1, x2, y2, 0); }
    public ZoneBorders(int x1, int y1, int x2, int y2, int plane) {
        this.x1 = x1; this.y1 = y1; this.x2 = x2; this.y2 = y2; this.plane = plane;
    }
}
