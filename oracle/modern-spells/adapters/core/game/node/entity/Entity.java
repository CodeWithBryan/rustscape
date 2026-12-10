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
/** Adapter: the entity members the sources call, recorded; attribute values live in the entity's "attr" (the case's, or another player's). */
public abstract class Entity extends Node {
    /** A stored value as the case holds it: an item list becomes [[id, amount], ...], a location [x, y, z], a lambda its class name. */
    @SuppressWarnings("unchecked")
    public static Object json(Object value) {
        if (value instanceof ArrayList) {
            JSONArray a = new JSONArray();
            for (Object o : (ArrayList<?>) value) a.add(((Item) o).json());
            return a;
        }
        if (value instanceof Item[]) {
            JSONArray a = new JSONArray();
            for (Item i : (Item[]) value) a.add(i.json());
            return a;
        }
        if (value instanceof core.game.world.map.Location) return ((core.game.world.map.Location) value).json();
        if (value instanceof kotlin.Function) return value.getClass().getName();
        return value;
    }
    /** isPlayer, isTeleBlocked and dispatch as an Entity (AncientTeleportPlugin's receiver); Player overrides the last two. */
    public boolean isPlayer() { return this instanceof Player; }
    public boolean isTeleBlocked() { return false; }
    public void dispatch(core.game.event.Event event) { W.emit("dispatch", event.describe()); }
    private JSONObject attrs() { return (JSONObject) W.stateOf(this).get("attr"); }
    @SuppressWarnings("unchecked")
    public void setAttribute(String key, Object value) {
        W.emitAs(this, "setAttribute", key, json(value));
        if (value instanceof kotlin.Function) W.lambdas.put(key, value);
        attrs().put(key, json(value));
    }
    @SuppressWarnings("unchecked")
    public <T> T getAttribute(String key, T fallback) {
        W.emitAs(this, "getAttribute", key);
        Object value = attrs().get(key);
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
    /** getAttribute(key): null when absent; a lambda the content stored comes back as that object. */
    public <T> T getAttribute(String key) {
        W.emitAs(this, "getAttribute", key);
        Object value = attrs().get(key);
        if (value == null) return null;
        Object lambda = W.lambdas.get(key);
        if (lambda != null && value.equals(json(lambda))) return (T) lambda;
        if (value instanceof Number) return (T) (Object) ((Number) value).intValue();
        return (T) value;
    }
    public void removeAttribute(String key) { W.emitAs(this, "removeAttribute", key); attrs().remove(key); }
    public boolean visualize(Animation animation, Graphics graphics) {
        W.emitAs(this, "visualize", animation.getId(), animation.getPriority().name(), graphics.getId(), graphics.getHeight(), graphics.getDelay());
        return true;
    }
    public void lock(int ticks) { W.emitAs(this, "lock", ticks); }
    public void faceLocation(core.game.world.map.Location location) { W.emitAs(this, "faceLocation", location == null ? null : location.json()); }
    public void face(Entity entity) { W.emitAs(this, "faceEntity", entity.getId()); }
    /** faceTemporary(entity, ticks): the target's id. */
    public boolean faceTemporary(Entity entity, int ticks) { W.emitAs(this, "faceTemporary", entity.getId(), ticks); return true; }
    /** graphics(graphics): null is recorded as null. */
    public boolean graphics(Graphics graphics) {
        W.emitAs(this, "graphics", graphics == null ? null : row(graphics.getId(), graphics.getHeight(), graphics.getDelay()));
        return true;
    }
    /** animate(animation): null is recorded as null. */
    public boolean animate(Animation animation) {
        W.emitAs(this, "animate", animation == null ? null : row(animation.getId(), animation.getPriority().name()));
        return true;
    }
    @SuppressWarnings("unchecked")
    private static JSONArray row(Object... values) { JSONArray a = new JSONArray(); for (Object v : values) a.add(v); return a; }
    public Skills getSkills() { return new Skills(this); }
    public ActionLocks getLocks() { return new ActionLocks(this); }
    public TeleportManager getTeleporter() { return new TeleportManager(); }
    public Properties getProperties() { return new Properties(this); }
    public core.game.node.entity.impl.Animator getAnimator() { return new core.game.node.entity.impl.Animator(this); }
    /** getZoneMonitor() as an Entity (TeleotherSpells' receiver): the player's monitor. */
    public core.game.node.entity.player.Player.ZoneMonitor getZoneMonitor() { return new core.game.node.entity.player.Player.ZoneMonitor((core.game.node.entity.player.Player) this); }
    public core.game.node.entity.combat.ImpactHandler getImpactHandler() { return new core.game.node.entity.combat.ImpactHandler(this); }
    /** getExtension(clazz): the case's bounty hunter activity, the only extension the sources ask for. */
    @SuppressWarnings("unchecked")
    public <T> T getExtension(Class<T> clazz) {
        W.emit("extension", clazz.getSimpleName());
        if (clazz == core.game.node.entity.combat.equipment.WeaponInterface.class)
            return W.flag("weaponInterface") ? (T) new core.game.node.entity.combat.equipment.WeaponInterface() : null;
        if (!(W.state.get("bounty") instanceof JSONObject)) return null;
        return (T) new content.minigame.bountyhunter.BountyHunterActivity((JSONObject) W.state.get("bounty"));
    }
}
