package core.game.world.map;
/** Adapter: the original's steps and getDirection. */
public enum Direction {
    NORTH_WEST(-1, 1), NORTH(0, 1), NORTH_EAST(1, 1), WEST(-1, 0), EAST(1, 0), SOUTH_WEST(-1, -1), SOUTH(0, -1), SOUTH_EAST(1, -1);
    private final int stepX, stepY;
    Direction(int x, int y) { stepX = x; stepY = y; }
    public int getStepX() { return stepX; } public int getStepY() { return stepY; }
    public static Direction getDirection(Location location, Location l) { return getDirection(l.getX() - location.getX(), l.getY() - location.getY()); }
    public static Direction getDirection(int diffX, int diffY) {
        if (diffX < 0) { if (diffY < 0) return SOUTH_WEST; else if (diffY > 0) return NORTH_WEST; return WEST; }
        else if (diffX > 0) { if (diffY < 0) return SOUTH_EAST; else if (diffY > 0) return NORTH_EAST; return EAST; }
        if (diffY < 0) return SOUTH; return NORTH;
    }
}
