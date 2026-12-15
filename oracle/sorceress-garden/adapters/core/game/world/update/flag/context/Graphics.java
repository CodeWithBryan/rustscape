package core.game.world.update.flag.context;
import org.json.simple.JSONArray;
/** Adapter: a graphic's id, height and delay as the original's constructors set them. */
public class Graphics {
    private final int id, height, delay;
    public Graphics(int id) { this(id, 0, 0); }
    public Graphics(int id, int height) { this(id, height, 0); }
    public Graphics(int id, int height, int delay) { this.id = id; this.height = height; this.delay = delay; }
    @SuppressWarnings("unchecked")
    public JSONArray json() { JSONArray a = new JSONArray(); a.add(id); a.add(height); a.add(delay); return a; }
}
