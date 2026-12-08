package core.game.world.update.flag.context;

/** Adapter: an animation id (Animation.create, RESET). */
public class Animation {
    public static final Animation RESET = new Animation(-1);
    private final int id;
    public Animation(int id) { this.id = id; }
    public static Animation create(int id) { return new Animation(id); }
    public int getId() { return id; }
}
