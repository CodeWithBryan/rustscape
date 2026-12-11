package core.game.node.scenery;
import core.game.node.Node;
import core.game.world.map.Location;
import oracle.W;
import org.json.simple.JSONObject;
/** Adapter: a declared scenery ("sceneries": tag -> {id, x, y, z, name, life}). */
public class Scenery extends Node {
    public final String tag;
    public Scenery(String tag, int id, Location l, String name) { super(id, l); this.tag = tag; this.name = name; }
    public Scenery transform(int id) { return new Scenery(tag + ">" + id, id, location, name); }
    public final class Attributes {
        public int getAttribute(String key, int fail) {
            W.emit("sceneryLife", tag);
            JSONObject s = (JSONObject) ((JSONObject) W.state.get("sceneries")).get(tag);
            return s == null ? fail : W.num(s, "life", fail);
        }
        @SuppressWarnings("unchecked")
        public void setAttribute(String key, Object value) {
            W.emit("setSceneryLife", tag, value);
            JSONObject all = (JSONObject) W.state.get("sceneries");
            JSONObject s = (JSONObject) all.get(tag);
            if (s == null) { s = new JSONObject(); all.put(tag, s); }
            s.put("life", value);
        }
    }
    public Attributes getAttributes() { return new Attributes(); }
}
