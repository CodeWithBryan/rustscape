package core.game.world.map.path;

/** Adapter: the finders by name. */
public final class Pathfinder {
    public static final Pathfinder DUMB = new Pathfinder("DUMB");
    public static final Pathfinder SMART = new Pathfinder("SMART");
    public final String name;

    private Pathfinder(String name) {
        this.name = name;
    }
}
