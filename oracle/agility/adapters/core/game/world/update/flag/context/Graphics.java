package core.game.world.update.flag.context;
// Graphics.create(id): the id the recording world reports.
public class Graphics {
    private final int id;
    public Graphics(int id) { this.id = id; }
    public static Graphics create(int id) { return new Graphics(id); }
    public int getId() { return id; }
}
