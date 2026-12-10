package core.game.world.map;
import core.game.node.Node;
/** Adapter: x, y and z (a Node, as `face` matches it). */
public final class Location extends Node {
    public final int x, y, z;
    public Location(int x, int y, int z) { this.x = x; this.y = y; this.z = z; }
    public Location(int x, int y) { this(x, y, 0); }
    @Override public int getId() { return 0; }
    public int getX() { return x; }
    public int getY() { return y; }
    public int getZ() { return z; }
}
