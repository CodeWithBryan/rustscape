package core.game.world.update.flag.context;
/** Adapter: an animation by id (Animation.create as the original's constructor). */
public class Animation {
    private final int id;
    public Animation(int id) { this.id = id; }
    public static Animation create(int id) { return new Animation(id); }
    public int getId() { return id; }
}
