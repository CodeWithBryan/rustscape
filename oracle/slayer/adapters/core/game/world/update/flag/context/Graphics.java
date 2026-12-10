package core.game.world.update.flag.context;
/** Adapter: Graphics.create(id) is new Graphics(id, 0, 0) as in the original. */
public final class Graphics {
    public final int id, height, delay;
    public Graphics(int id, int height, int delay) { this.id = id; this.height = height; this.delay = delay; }
    public static Graphics create(int id) { return new Graphics(id, 0, 0); }
}
