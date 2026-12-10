package core.game.world.update.flag.context;
public class Animation {
    public final int id;
    public Animation(int id) { this.id = id; }
    public static Animation create(int id) { return new Animation(id); }
}
