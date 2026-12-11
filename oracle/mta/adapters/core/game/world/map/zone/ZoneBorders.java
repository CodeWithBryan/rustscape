package core.game.world.map.zone;
public final class ZoneBorders {
    public final int x1, y1, x2, y2, plane; public final boolean zero;
    public ZoneBorders(int x1, int y1, int x2, int y2) { this(x1, y1, x2, y2, 0, false); }
    public ZoneBorders(int x1, int y1, int x2, int y2, int plane) { this(x1, y1, x2, y2, plane, false); }
    public ZoneBorders(int x1, int y1, int x2, int y2, int plane, boolean zero) { this.x1 = x1; this.y1 = y1; this.x2 = x2; this.y2 = y2; this.plane = plane; this.zero = zero; }
    public int getSouthWestX() { return x1; } public int getSouthWestY() { return y1; }
}
