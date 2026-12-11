package core.game.world.map.zone;
/** Adapter: the corners and the plane when one is given. */
public final class ZoneBorders {
    final int[] corners;
    final Integer plane;
    public ZoneBorders(int x1, int y1, int x2, int y2) { corners = new int[] { x1, y1, x2, y2 }; plane = null; }
    public ZoneBorders(int x1, int y1, int x2, int y2, int plane) { corners = new int[] { x1, y1, x2, y2 }; this.plane = plane; }
}
