package core.game.world.map;

/** Adapter: Direction's steps, values and get(rotation) as the original declares them. Not a port. */
public enum Direction {
    NORTH_WEST(-1, 1, 7), NORTH(0, 1, 0), NORTH_EAST(1, 1, 4), WEST(-1, 0, 3), EAST(1, 0, 1),
    SOUTH_WEST(-1, -1, 6), SOUTH(0, -1, 2), SOUTH_EAST(1, -1, 5);
    private final int stepX, stepY;
    public final int value;
    Direction(int stepX, int stepY, int value) { this.stepX = stepX; this.stepY = stepY; this.value = value; }
    public static Direction get(int rotation) {
        for (Direction dir : Direction.values()) if (dir.value == rotation) return dir;
        throw new IllegalArgumentException("Invalid direction value - " + rotation);
    }
    public int getStepX() { return stepX; }
    public int getStepY() { return stepY; }
}
