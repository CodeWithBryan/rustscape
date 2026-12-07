package core.game.world.map.zone;
// The borders a zone registers: the four coordinates as given.
public class ZoneBorders {
    private final int x1, y1, x2, y2;
    public ZoneBorders(int x1, int y1, int x2, int y2) { this.x1 = x1; this.y1 = y1; this.x2 = x2; this.y2 = y2; }
    public Object describe() { return oracle.W.list(x1, y1, x2, y2); }
}
