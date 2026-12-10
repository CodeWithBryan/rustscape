package core.game.world.map.zone;

/** Adapter: the borders' corners. */
public class ZoneBorders {
    public final int x1, y1, x2, y2;
    public ZoneBorders(int x1, int y1, int x2, int y2) { this.x1 = x1; this.y1 = y1; this.x2 = x2; this.y2 = y2; }
    public static ZoneBorders forRegion(int id) {
        int x = ((id >> 8) & 0xFF) << 6, y = (id & 0xFF) << 6;
        return new ZoneBorders(x, y, x + 63, y + 63);
    }
    public java.util.List<Integer> list() { return java.util.Arrays.asList(x1, y1, x2, y2); }
}
