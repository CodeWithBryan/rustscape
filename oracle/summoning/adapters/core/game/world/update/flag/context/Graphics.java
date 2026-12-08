package core.game.world.update.flag.context;
/** Adapter: an id, a height and a delay, with the pinned create spliced verbatim. */
public class Graphics {
    private final int id, height, delay;
    /** Compile-only (FluffyDialogue's constant). */
    public Graphics(int id) { this(id, 0, 0); }
    public Graphics(int id, int height, int delay) { this.id = id; this.height = height; this.delay = delay; }
    /* GRAPHICS_CREATE */
    public int getId() { return id; }
    public int getHeight() { return height; }
    public int getDelay() { return delay; }
}
