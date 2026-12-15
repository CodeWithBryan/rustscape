package core.game.world.update.flag.context;
/** Adapter: an id, a height and a delay, with the pinned one-argument constructor spliced verbatim. */
public class Graphics {
    private final int id, height, delay;
    /* GRAPHICS_ID */
    public Graphics(int id, int height, int delay) { this.id = id; this.height = height; this.delay = delay; }
    public int getId() { return id; }
    public int getHeight() { return height; }
    public int getDelay() { return delay; }
}
