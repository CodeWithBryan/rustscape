package core.game.world.map.build;

import core.game.node.entity.player.Player;
import core.game.node.scenery.Scenery;
import core.game.world.map.Location;
import core.game.world.map.Region;
import core.game.world.map.RegionChunk;
import core.game.world.map.zone.RegionZone;
import core.game.world.map.zone.ZoneBorders;
import java.util.ArrayList;
import java.util.Comparator;
import java.util.List;
import oracle.W;
import org.json.simple.JSONArray;

/**
 * Adapter: DynamicRegion.create(id) makes the k-th copy at the case's "bases"[k] (else (6400 + 128k, 2560)) and places the
 * case's "objects" on it. getRegionId answers the copied id; "active" is state the case sets (true).
 */
public class DynamicRegion extends Region {
    private final int regionId;
    private final List<RegionZone> zones = new ArrayList<RegionZone>() {
        @Override public boolean add(RegionZone z) { W.emit("addRegionZone", DynamicRegion.this, z.activity()); return super.add(z); }
        @Override public void clear() { W.emit("clearRegionZones", DynamicRegion.this); super.clear(); }
    };
    private DynamicRegion(int regionId, int x, int y) { super(x, y); this.regionId = regionId; }

    public static DynamicRegion create(int regionId) {
        int k = W.regions.size();
        int bx = 6400 + 128 * k, by = 2560;
        JSONArray bases = (JSONArray) W.state.get("bases");
        if (bases != null && k < bases.size()) {
            JSONArray b = (JSONArray) bases.get(k);
            bx = W.num(b.get(0), bx);
            by = W.num(b.get(1), by);
        }
        DynamicRegion r = new DynamicRegion(regionId, bx >> 6, by >> 6);
        W.regions.add(r);
        W.emit("createRegion", regionId, r);
        JSONArray objects = (JSONArray) W.state.get("objects");
        if (objects != null) for (Object o : objects) W.objects.add(W.scenery((JSONArray) o, bx, by));
        return r;
    }
    @Override public int getRegionId() { return regionId; }
    public void flagActive() { W.emit("flagActive", this); }
    public void toggleMulticombat() { W.emit("multicombat", this); }
    public void setMusicId(int id) { W.emit("music", this, id); }
    public Location getBaseLocation() { return Location.create(x << 6, y << 6, 0); }
    public ZoneBorders getBorders() { return new ZoneBorders(x << 6, y << 6, (x << 6) + 63, (y << 6) + 63); }
    public List<RegionZone> getRegionZones() { return zones; }
    public List<Scenery> assembleObjectList(int z) {
        List<Scenery> list = new ArrayList<>();
        for (Scenery o : W.objects) if (W.inSquare(o.getLocation(), x, y)) list.add(o);
        return list;
    }
    /** The players by chunk (x, then y, then plane), each chunk in the world's order. */
    public RegionChunk[][][] getChunks() {
        RegionChunk[][][] chunks = new RegionChunk[8][8][4];
        for (int cx = 0; cx < 8; cx++) for (int cy = 0; cy < 8; cy++) for (int z = 0; z < 4; z++) {
            List<Player> list = new ArrayList<>();
            for (Player p : assemblePlayerList(0)) {
                Location l = p.getLocation();
                if (l.getLocalX() >> 3 == cx && l.getLocalY() >> 3 == cy && l.getZ() == z) list.add(p);
            }
            chunks[cx][cy][z] = new RegionChunk(list);
        }
        return chunks;
    }
}
