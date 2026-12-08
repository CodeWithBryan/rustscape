package core.game.world.map;
// The four directions getLogicalDirection answers, with their steps; getLogicalDirection is original text.
public enum Direction {
    NORTH(0, 1), EAST(1, 0), SOUTH(0, -1), WEST(-1, 0);
    private final int stepX, stepY;
    Direction(int stepX, int stepY) { this.stepX = stepX; this.stepY = stepY; }
    public int getStepX() { return stepX; }
    public int getStepY() { return stepY; }
    /* LOGICAL_DIRECTION */
    public static Direction get(int value) { throw new UnsupportedOperationException("Direction.get is not used by the driver"); }
}
