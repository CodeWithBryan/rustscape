package core.game.world.update.flag.context;
/** Adapter: a graphic's id, height and delay (the constructors the sources call). */
public final class Graphics {
    private final int id, height, delay;
    public Graphics(int id) { this(id, 0, 0); }
    public Graphics(int id, int height) { this(id, height, 0); }
    public Graphics(int id, int height, int delay) { this.id = id; this.height = height; this.delay = delay; }
    public static Graphics create(int id, int height) { return new Graphics(id, height); }
    public static Graphics create(int id) { return new Graphics(id); }
    /** Graphics.send(graphics, location): the positioned graphic for the region's players. */
    public static void send(Graphics g, core.game.world.map.Location at) { oracle.W.emit("graphicsAt", g.getId(), g.getHeight(), g.getDelay(), at.json()); }
    public int getId() { return id; }
    public int getHeight() { return height; }
    public int getDelay() { return delay; }
}
