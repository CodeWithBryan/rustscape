package core.game.world.map.zone;

import java.util.ArrayList;
import java.util.List;

/** Adapter: four corners and the exceptions added. */
public class ZoneBorders {
    public final int x1, y1, x2, y2;
    public final List<ZoneBorders> exceptions = new ArrayList<>();
    public ZoneBorders(int x1, int y1, int x2, int y2) { this.x1 = x1; this.y1 = y1; this.x2 = x2; this.y2 = y2; }
    public void addException(ZoneBorders exception) { exceptions.add(exception); }
}
