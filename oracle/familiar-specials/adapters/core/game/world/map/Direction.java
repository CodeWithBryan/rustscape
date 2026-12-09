package core.game.world.map;
// The four directions getLogicalDirection answers, with their steps and values; getLogicalDirection and get are
// original text.
public enum Direction {
    NORTH(0, 1, 0), EAST(1, 0, 1), SOUTH(0, -1, 2), WEST(-1, 0, 3);
    private final int stepX, stepY, value;
    Direction(int stepX, int stepY, int value) { this.stepX = stepX; this.stepY = stepY; this.value = value; }
    public int getStepX() { return stepX; }
    public int getStepY() { return stepY; }
    /* LOGICAL_DIRECTION */
    /* DIRECTION_GET */
}
