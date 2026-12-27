package core.game.world.update.flag.context;

/** Adapter: an animation id; getDuration from the case's "durations" (unrecorded, default 1). Not a port. */
public class Animation {
    public static final Animation RESET = new Animation(-1);
    private final int id;
    public Animation(int id) { this.id = id; }
    public static Animation create(int id) { return new Animation(id); }
    public int getId() { return id; }
    public int getDuration() { return oracle.W.duration(id); }
}
