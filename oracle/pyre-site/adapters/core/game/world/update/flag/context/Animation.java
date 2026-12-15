package core.game.world.update.flag.context;

/** Adapter: an animation id; getDuration answers the case's "durations". Not a port. */
public class Animation {
    private final int id;
    public Animation(int id) { this.id = id; }
    public static Animation create(int id) { return new Animation(id); }
    public int getId() { return id; }
    public int getDuration() { return oracle.W.duration(id); }
}
