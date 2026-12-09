package core.game.world.map;
// x, y, z with the members the classes call; getDistance is the original's (transcribed beside it).
public class Location {
    private final int x, y, z;
    public Location(int x, int y, int z) { this.x = x; this.y = y; this.z = z; }
    public static Location create(int x, int y, int z) { return new Location(x, y, z); }
    public int getRegionId() { return (x >> 6) << 8 | (y >> 6); }
    public int getX() { return x; }
    public int getY() { return y; }
    public int getZ() { return z; }
    public Location transform(Direction dir, int steps) { return new Location(x + dir.getStepX() * steps, y + dir.getStepY() * steps, z); }
    public Location transform(Direction dir) { return transform(dir, 1); }
    public Location transform(int diffX, int diffY, int z) { return new Location(x + diffX, y + diffY, (this.z + z) % 4); }
    /* GET_DISTANCE */
    @Override public boolean equals(Object o) {
        if (!(o instanceof Location)) return false;
        Location l = (Location) o;
        return l.x == x && l.y == y && l.z == z;
    }
    @Override public int hashCode() { return (z << 30) | (x << 15) | y; }
    public double getDistance(Location other) {
        int dx = x - other.x, dy = y - other.y;
        return Math.sqrt(dx * dx + dy * dy);
    }
}
