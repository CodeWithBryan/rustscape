package core.game.world.update.flag.context;
/** Adapter: the id and height. */
public final class Graphics {
    public final int id, height;
    public Graphics(int id) { this(id, 0); }
    public Graphics(int id, int height) { this.id = id; this.height = height; }
    public static Graphics create(int id) { return new Graphics(id); }
}
