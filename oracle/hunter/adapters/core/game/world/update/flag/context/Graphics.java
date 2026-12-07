package core.game.world.update.flag.context;
/** Adapter: a graphic's id. */
public class Graphics {
    private final int id;
    public Graphics(int id) { this.id = id; }
    public Graphics(int id, int height) { this.id = id; }
    public static Graphics create(int id) { return new Graphics(id); }
    public int getId() { return id; }
}
