package core.game.node.entity;
import core.game.node.Node;
import core.game.node.item.Item;
import core.game.world.update.flag.context.Animation;
import core.game.world.update.flag.context.Graphics;
import java.util.ArrayList;
import oracle.W;
import org.json.simple.JSONArray;
import org.json.simple.JSONObject;
/** Adapter: the entity members the sources call, recorded; attribute values live in the case's "attr". */
public abstract class Entity extends Node {
    /** A stored value as the case holds it: an item list becomes [[id, amount], ...]. */
    @SuppressWarnings("unchecked")
    public static Object json(Object value) {
        if (value instanceof ArrayList) {
            JSONArray a = new JSONArray();
            for (Object o : (ArrayList<?>) value) a.add(((Item) o).json());
            return a;
        }
        return value;
    }
    @SuppressWarnings("unchecked")
    public void setAttribute(String key, Object value) {
        W.emit("setAttribute", key, json(value));
        W.object("attr").put(key, json(value));
    }
    @SuppressWarnings("unchecked")
    public <T> T getAttribute(String key, T fallback) {
        W.emit("getAttribute", key);
        Object value = W.object("attr").get(key);
        if (value == null) return fallback;
        if (value instanceof Number) return (T) (Object) ((Number) value).intValue();
        if (value instanceof JSONArray) {
            ArrayList<Item> items = new ArrayList<>();
            for (Object o : (JSONArray) value) {
                JSONArray p = (JSONArray) o;
                items.add(new Item(((Number) p.get(0)).intValue(), ((Number) p.get(1)).intValue()));
            }
            return (T) items;
        }
        return (T) value;
    }
    public void removeAttribute(String key) { W.emit("removeAttribute", key); W.object("attr").remove(key); }
    public boolean visualize(Animation animation, Graphics graphics) {
        W.emit("visualize", animation.getId(), animation.getPriority().name(), graphics.getId(), graphics.getHeight(), graphics.getDelay());
        return true;
    }
    public void lock(int ticks) { W.emit("lock", ticks); }
    public void faceLocation(core.game.world.map.Location location) { W.emit("faceLocation", location == null ? null : location.json()); }
    public void face(Entity entity) { W.emit("faceEntity", entity.getId()); }
}
