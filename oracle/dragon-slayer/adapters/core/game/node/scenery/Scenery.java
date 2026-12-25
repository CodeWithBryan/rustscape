package core.game.node.scenery;
import core.game.node.Node;
import core.game.world.map.Location;
import oracle.W;
import org.json.simple.JSONArray;
/** Adapter: a scenery (id, location, rotation); transform(id) is Scenery's (the same location and rotation). */
public class Scenery extends Node {
    private final int id, rotation;
    public Scenery(int id, Location location) { this(id, location, 0); }
    public Scenery(int id, Location location, int rotation) { this.id = id; this.location = location; this.rotation = rotation; }
    @Override public int getId() { return id; }
    public int getRotation() { return rotation; }
    public Scenery transform(int id) { return new Scenery(id, location, rotation); }
    @SuppressWarnings("unchecked")
    public JSONArray who() { JSONArray a = new JSONArray(); a.add(id); a.add(W.loc(location)); a.add(rotation); return a; }
}
