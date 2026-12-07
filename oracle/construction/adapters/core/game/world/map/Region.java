package core.game.world.map;

/**
 * Adapter: a region of 8 x 8 chunks on four planes whose chunks are only
 * identities (the template chunk a room is copied from). Region.load is
 * recorded; nothing is parsed.
 */
public class Region {
    public static final int SIZE = 64;
    public static final int PLANES = 4;
    public static final int CHUNKS_SIZE = 8;
    private final int id;
    private final RegionChunk[][][] chunks = new RegionChunk[8][8][4];
    public Region(int id) {
        this.id = id;
        for (int x = 0; x < 8; x++) for (int y = 0; y < 8; y++) for (int z = 0; z < 4; z++) chunks[x][y][z] = new RegionChunk(id, x, y, z);
    }
    public int getId() { return id; }
    public RegionChunk[][][] getChunks() { return chunks; }
    public static void load(Region region, boolean build) { oracle.W.emit("regionLoad", region.id, build); }
    public static void load(Region region) { load(region, false); }
}
