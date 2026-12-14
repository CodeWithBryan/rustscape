package core.game.world.update.flag.context;

/** Adapter: a graphic id and height. */
public class Graphics {
    private final int id, height;
    public Graphics(int id, int height) { this.id = id; this.height = height; }
    public static Graphics create(int id, int height) { return new Graphics(id, height); }
    public int getId() { return id; }
    public int getHeight() { return height; }
}
