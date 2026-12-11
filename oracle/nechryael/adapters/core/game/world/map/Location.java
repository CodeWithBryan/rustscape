package core.game.world.map;

/** Location's coordinates and transform(dir, steps) (the original body of Location.kt). */
public class Location {
    private final int x, y, z;
    public Location(int x, int y, int z) { this.x = x; this.y = y; this.z = z; }
    public int getX() { return x; }
    public int getY() { return y; }
    public int getZ() { return z; }
    public Location transform(Direction dir, int steps) {
        return new Location(x + dir.getStepX() * steps, y + dir.getStepY() * steps, z);
    }
}
