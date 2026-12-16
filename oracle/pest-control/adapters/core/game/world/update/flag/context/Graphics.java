package core.game.world.update.flag.context;

import core.game.world.map.Location;
import oracle.W;

/** Adapter: a graphics id; send(graphics, location) is recorded. */
public final class Graphics {
    private final int id;
    public Graphics(int id) { this.id = id; }
    public Graphics(int id, int height) { this.id = id; }
    public static Graphics create(int id) { return new Graphics(id); }
    public int getId() { return id; }
    public static void send(Graphics g, Location l) { W.emit("graphicsAt", g.id, l); }
}
