package core.game.world.update.flag.context;
// Graphics.create(id) and Graphics(id, height): the id (and height) the recording world reports.
public class Graphics {
    private final int id;
    private final int height;
    public Graphics(int id) { this(id, 0); }
    public Graphics(int id, int height) { this.id = id; this.height = height; }
    public static Graphics create(int id) { return new Graphics(id); }
    public int getId() { return id; }
    public int getHeight() { return height; }
}
