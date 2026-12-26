package core.game.world.update.flag.context;

/** Adapter: a graphics id, height and delay. Not a port. */
public class Graphics {
    public final int id, height, delay;
    public Graphics(int id) { this(id, 0, 0); }
    public Graphics(int id, int height, int delay) { this.id = id; this.height = height; this.delay = delay; }
    public static Graphics create(int id) { return new Graphics(id); }
}
