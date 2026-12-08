package core.game.world.map;

import core.game.node.scenery.Scenery;

/** Adapter: a template chunk's identity (region, chunk x, chunk y, plane). */
public class RegionChunk {
    public static final int SIZE = 8;
    public static final int ARRAY_SIZE = 5;
    public final int region, x, y, plane;
    public RegionChunk(int region, int x, int y, int plane) { this.region = region; this.x = x; this.y = y; this.plane = plane; }
    @SuppressWarnings("unchecked")
    public org.json.simple.JSONArray json() {
        org.json.simple.JSONArray a = new org.json.simple.JSONArray();
        a.add((long) region); a.add((long) x); a.add((long) y); a.add((long) plane);
        return a;
    }
    public RegionChunk copy() { throw oracle.W.unreached("RegionChunk.copy"); }
    public int getRotation() { throw oracle.W.unreached("RegionChunk.getRotation"); }
    public void rotate(Direction direction) { throw oracle.W.unreached("RegionChunk.rotate"); }
    public Location getCurrentBase() { throw oracle.W.unreached("RegionChunk.getCurrentBase"); }
    public int getIndex(int x, int y, int objectId, int def) { throw oracle.W.unreached("RegionChunk.getIndex"); }
    public Scenery[][][] getObjects() { throw oracle.W.unreached("RegionChunk.getObjects"); }
    public Scenery[] getObjects(int x, int y) { throw oracle.W.unreached("RegionChunk.getObjects"); }
    public static int[] getRotatedPosition(int x, int y, int sizeX, int sizeY, int rotation, int chunkRotation) { throw oracle.W.unreached("RegionChunk.getRotatedPosition"); }
}
