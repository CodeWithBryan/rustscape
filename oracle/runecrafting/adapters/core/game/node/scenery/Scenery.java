package core.game.node.scenery;
import core.game.node.Node;
import core.game.world.map.Location;
/** Adapter: a scenery of a declared id and location. */
public class Scenery extends Node {
    private final int id;
    private final Location location;
    public Scenery(int id, Location location) { this.id = id; this.location = location; }
    @Override public int getId() { return id; }
    @Override public Location getLocation() { return location; }
    /** The definition's name: the case's "sceneryNames", null otherwise. */
    @Override public String getName() {
        org.json.simple.JSONObject names = oracle.W.map("sceneryNames");
        return names == null ? null : (String) names.get(Integer.toString(id));
    }
}
