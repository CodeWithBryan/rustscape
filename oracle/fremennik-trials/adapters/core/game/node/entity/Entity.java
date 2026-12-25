package core.game.node.entity;

import core.game.world.map.Location;
import core.game.world.update.flag.context.Animation;
import java.util.HashMap;
import java.util.Map;
import oracle.W;

/**
 * Adapter: the Entity members the classes call. Attributes are the player's (W.attributes) or the NPC's own map,
 * stored without the "/save:" prefix as GameAttributes does; every change and every action is recorded. Not a port.
 */
public class Entity extends core.game.node.Node {
    private final core.game.node.entity.impl.Properties properties = new core.game.node.entity.impl.Properties(this);
    private final core.game.node.entity.impl.WalkingQueue walkingQueue = new core.game.node.entity.impl.WalkingQueue(this);
    private final core.game.node.entity.impl.Animator animator = new core.game.node.entity.impl.Animator(this);

    protected Map<String, Object> attrs() {
        return W.npcAttributes.computeIfAbsent(this, k -> new HashMap<>());
    }
    public void setAttribute(String key, Object value) {
        W.emit("setAttribute", W.name(this), key, value);
        attrs().put(W.strip(key), value);
    }
    @SuppressWarnings("unchecked")
    public <T> T getAttribute(String key, T fail) {
        Object v = attrs().get(W.strip(key));
        return v == null ? fail : (T) v;
    }
    public void removeAttribute(String key) {
        W.emit("removeAttribute", W.name(this), key);
        attrs().remove(W.strip(key));
    }
    /** Entity.incrementAttribute(key, amount): attributes.setAttribute(key, attributes.getAttribute(key, 0) + amount). */
    public void incrementAttribute(String key, int amount) {
        W.emit("incrementAttribute", W.name(this), key, amount);
        Object v = attrs().get(W.strip(key));
        attrs().put(W.strip(key), (v == null ? 0 : (Integer) v) + amount);
    }
    public core.game.node.entity.impl.Properties getProperties() { return properties; }
    public core.game.node.entity.impl.WalkingQueue getWalkingQueue() { return walkingQueue; }
    public core.game.node.entity.impl.Animator getAnimator() { return animator; }
    public core.game.node.entity.skill.Skills getSkills() { throw new IllegalStateException("Entity.getSkills of a non-player is not modelled"); }
    public void lock() { W.emit("lock", W.name(this)); }
    public void unlock() { W.emit("unlock", W.name(this)); }
    public boolean face(Entity entity) { W.emit("face", W.name(this), W.name(entity)); return true; }
    public boolean animate(Animation animation) {
        W.emit("animate", W.name(this), animation.getId(), animation.priorityName());
        return true;
    }
    public boolean sendChat(String text) { W.emit("chat", W.name(this), text); return true; }
    public void teleport(Location to) { W.emit("teleport", W.name(this), W.loc(to)); }
    public void attack(core.game.node.Node node) { W.emit("attack", W.name(this), W.name(node)); }
    public void moveStep() { W.emit("moveStep", W.name(this)); }
    public void init() { W.emit("init", W.name(this)); }
    public void clear() { W.emit("clear", W.name(this)); active = false; }
    public void startDeath(Entity killer) { W.emit("startDeath", W.name(this), W.name(killer)); }
    public void finalizeDeath(Entity killer) { W.emit("finalizeDeath", W.name(this), W.name(killer)); }
    public void sendImpact(core.game.node.entity.combat.BattleState state) { W.emit("sendImpact", W.name(this)); }
    public boolean canSelectTarget(Entity target) { return true; }
    public boolean isPlayer() { return false; }
    public boolean isTeleBlocked() { return false; }
    @SuppressWarnings("unchecked")
    public <T> T getExtension(Class<?> clazz) { return (T) W.extensions.get(clazz); }
    public void addExtension(Class<?> clazz, Object object) {
        W.emit("addExtension", W.name(this), clazz.getSimpleName());
        W.extensions.put(clazz, object);
    }
    public void removeExtension(Class<?> clazz) {
        W.emit("removeExtension", W.name(this), clazz.getSimpleName());
        W.extensions.remove(clazz);
    }
}
