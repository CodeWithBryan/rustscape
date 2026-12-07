package core.game.world.update.flag.context;
/** Adapter: an id and the case's declared duration. */
public class Animation {
    private final int id;
    public Animation(int id) { this.id = id; }
    public int getId() { return id; }
    public int getDuration() { return oracle.W.duration(id); }
}
