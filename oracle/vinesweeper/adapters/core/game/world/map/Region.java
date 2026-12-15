package core.game.world.map;

import core.game.node.entity.npc.NPC;
import java.util.ArrayList;
import java.util.List;
import oracle.W;

/** Adapter: a region's chunks over the declared field; load and assembleNpcList recorded. */
public class Region {
    private final int id;

    public Region(int id) {
        this.id = id;
    }

    public static void load(Region r) {
        W.emit("loadRegion", r.id);
    }

    public RegionChunk[][][] getChunks() {
        RegionChunk[][][] out = new RegionChunk[8][8][4];
        int bx = ((id >> 8) & 0xFF) << 6, by = (id & 0xFF) << 6;
        for (int cx = 0; cx < 8; cx++)
            for (int cy = 0; cy < 8; cy++)
                for (int z = 0; z < 4; z++) out[cx][cy][z] = new RegionChunk(bx + cx * 8, by + cy * 8, z);
        return out;
    }

    /** assembleNpcList(0): the declared region NPCs. */
    public List<NPC> assembleNpcList(int z) {
        List<NPC> out = new ArrayList<>();
        for (String l : W.local("region")) out.add(W.npcs.get(l));
        W.emit("assembleNpcList", id, z, new org.json.simple.JSONArray() {{ addAll(W.local("region")); }});
        return out;
    }
}
