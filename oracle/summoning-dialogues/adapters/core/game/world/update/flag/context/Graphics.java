package core.game.world.update.flag.context;
public class Graphics {
    public final int id;
    public Graphics(int id) { this.id = id; }
    public static Graphics create(int id) { return new Graphics(id); }
}
