package core.game.node.entity;
import core.game.node.Node;
import core.game.node.entity.impl.Properties;
import core.game.node.entity.lock.ActionLocks;
import core.game.node.entity.player.Player;
import core.game.node.entity.player.link.TeleportManager;
import core.game.node.entity.skill.Skills;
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
    /** faceTemporary(entity, ticks): the target's id. */
    public boolean faceTemporary(Entity entity, int ticks) { W.emit("faceTemporary", entity.getId(), ticks); return true; }
    /** graphics(graphics): null is recorded as null. */
    public boolean graphics(Graphics graphics) {
        W.emit("graphics", graphics == null ? null : row(graphics.getId(), graphics.getHeight(), graphics.getDelay()));
        return true;
    }
    /** animate(animation): null is recorded as null. */
    public boolean animate(Animation animation) {
        W.emit("animate", animation == null ? null : row(animation.getId(), animation.getPriority().name()));
        return true;
    }
    @SuppressWarnings("unchecked")
    private static JSONArray row(Object... values) { JSONArray a = new JSONArray(); for (Object v : values) a.add(v); return a; }
    public Skills getSkills() { return new Skills(); }
    public ActionLocks getLocks() { return new ActionLocks(); }
    public TeleportManager getTeleporter() { return new TeleportManager(); }
    public Properties getProperties() { return new Properties(); }
    public Player asPlayer() { return (Player) this; }
    /** getExtension(clazz): the case's bounty hunter activity, the only extension the sources ask for. */
    @SuppressWarnings("unchecked")
    public <T> T getExtension(Class<T> clazz) {
        W.emit("extension", clazz.getSimpleName());
        if (!(W.state.get("bounty") instanceof JSONObject)) return null;
        return (T) new content.minigame.bountyhunter.BountyHunterActivity((JSONObject) W.state.get("bounty"));
    }
}
