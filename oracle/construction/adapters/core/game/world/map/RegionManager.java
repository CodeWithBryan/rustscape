package core.game.world.map;

import java.util.HashMap;
import java.util.Map;

/** Adapter: RegionManager.forId's cache (a plain region made on a miss), cleared per case. */
public final class RegionManager {
    public static final Map<Integer, Region> REGIONS = new HashMap<>();
    public static Region forId(int id) { return REGIONS.computeIfAbsent(id, Region::new); }
    public static void addRegion(int id, Region region) { throw oracle.W.unreached("RegionManager.addRegion"); }
    public static int getClippingFlag(int z, int x, int y) { throw oracle.W.unreached("RegionManager.getClippingFlag"); }
}
