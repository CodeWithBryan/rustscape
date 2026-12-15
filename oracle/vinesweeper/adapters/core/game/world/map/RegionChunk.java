package core.game.world.map;

import core.game.node.scenery.Scenery;
import oracle.W;

/** Adapter: a chunk's objects (index 0 of each tile) read from the declared field. */
public class RegionChunk {
    public static final int ARRAY_SIZE = 4;
    public static final int SIZE = 8;
    private final int bx, by, z;

    RegionChunk(int bx, int by, int z) {
        this.bx = bx;
        this.by = by;
        this.z = z;
    }

    public Scenery[][][] getObjects() {
        Scenery[][][] out = new Scenery[SIZE][SIZE][ARRAY_SIZE];
        for (int x = 0; x < SIZE; x++)
            for (int y = 0; y < SIZE; y++) {
                Integer id = W.scenery(bx + x, by + y, z);
                if (id != null) out[x][y][0] = new Scenery(id, new Location(bx + x, by + y, z));
            }
        return out;
    }

    public Scenery[] getStatObjects(int x, int y) {
        Scenery[] out = new Scenery[ARRAY_SIZE];
        Integer id = W.statScenery(bx + x, by + y, z);
        if (id != null) out[0] = new Scenery(id, new Location(bx + x, by + y, z));
        return out;
    }
}
