package core.game.world.map.build;
/** Adapter: create is recorded; the region's id is the case's "regionId". */
public final class DynamicRegion {
    public static DynamicRegion create(int id) { oracle.W.emit("createRegion", id); return new DynamicRegion(); }
    public int getId() { return oracle.W.number("regionId"); }
}
