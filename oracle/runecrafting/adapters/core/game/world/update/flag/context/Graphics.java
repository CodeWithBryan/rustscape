package core.game.world.update.flag.context;
/** Adapter: an id and a height. */
public class Graphics {
    private final int id, height;
    public Graphics(int id) { this(id, 0); }
    public Graphics(int id, int height) { this.id = id; this.height = height; }
    public Graphics(int id, int height, int delay) { this(id, height); }
    public int getId() { return id; }
    public int getHeight() { return height; }
}
