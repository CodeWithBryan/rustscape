package core.game.world.map.build;

import core.game.world.map.Location;
import oracle.W;

/** Adapter: DynamicRegion.create records the copied region and answers the case's next declared base ("bases"). */
public class DynamicRegion {
    private final int id;
    private final Location base;
    private DynamicRegion(int id, Location base) { this.id = id; this.base = base; }
    public static DynamicRegion create(int regionId) {
        int[] b = W.base();
        DynamicRegion r = new DynamicRegion(((b[0] >> 6) << 8) | (b[1] >> 6), new Location(b[0], b[1], 0));
        W.emit("dynamicRegion", regionId, r.id, W.loc(r.base));
        return r;
    }
    public int getId() { return id; }
    public Location getBaseLocation() { return base; }
    public void setMusicId(int music) { W.emit("music", id, music); }
}
