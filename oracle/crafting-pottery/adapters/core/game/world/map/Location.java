package core.game.world.map;
import oracle.W;
/** Adapter: coordinates; the player's location answers from declared case state. */
public final class Location {
    public final int x, y, z;
    private Location(int x, int y, int z) { this.x = x; this.y = y; this.z = z; }
    public static Location create(int x, int y, int z) { return new Location(x, y, z); }
    public static Location ofPlayer() { return new Location(0, 0, 0); }
    public boolean withinDistance(Location other) {
        W.emit("withinDistance", other.x, other.y, other.z);
        return W.flag("near");
    }
}
