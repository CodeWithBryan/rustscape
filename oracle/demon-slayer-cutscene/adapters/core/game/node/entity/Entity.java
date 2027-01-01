package core.game.node.entity;
import core.game.node.Node;
import core.game.world.map.Direction;
import core.game.world.map.Location;
import core.game.world.update.flag.context.Animation;
import oracle.W;
/** Adapter: every entity call the Demon Slayer classes make is recorded with the entity's label; the attributes are
 * the case's "attrs" (a "/save:" key is stored without its prefix, as Entity.setAttribute does). */
public abstract class Entity extends Node {
    public void face(Entity entity) { W.emit("face", W.label(this), W.label(entity)); }
    public void faceLocation(Location l) { W.emit("faceLocation", W.label(this), W.label(l)); }
    public void setDirection(Direction d) { W.emit("setDirection", W.label(this), d.name()); }
    public void lock() { W.emit("lock", W.label(this)); }
    public void unlock() { W.emit("unlock", W.label(this)); }
    public boolean animate(Animation a) { W.emit("animate", W.label(this), a.getId()); return true; }
    public void sendChat(String text) { W.emit("sendChat", W.label(this), text); }
    public final Properties getProperties() { return new Properties(this); }
    public final Locks getLocks() { return new Locks(this); }
    public final WalkingQueue getWalkingQueue() { return new WalkingQueue(this); }
    @SuppressWarnings("unchecked")
    public <T> T getAttribute(String key, T fail) {
        W.emit("getAttribute", W.label(this), key, W.label(fail));
        Object v = W.attrs(this).get(key);
        return v == null ? fail : (T) v;
    }
    public void setAttribute(String key, Object value) {
        W.emit("setAttribute", W.label(this), key, W.label(value));
        W.attrs(this).put(key.startsWith("/save:") ? key.substring(6) : key, value);
    }
    public void removeAttribute(String key) {
        W.emit("removeAttribute", W.label(this), key);
        W.attrs(this).remove(key);
    }
    public static final class Properties {
        private final Entity owner;
        Properties(Entity owner) { this.owner = owner; }
        public void setTeleportLocation(Location l) { W.emit("teleport", W.label(owner), W.label(l)); }
        public void setAutocastSpell(core.game.node.entity.combat.spell.CombatSpell spell) { W.emit("autocast", W.label(owner), spell.id); }
        public CombatPulse getCombatPulse() { return new CombatPulse(owner); }
    }
    public static final class CombatPulse {
        private final Entity owner;
        CombatPulse(Entity owner) { this.owner = owner; }
        public void attack(Entity victim) { W.emit("attack", W.label(owner), W.label(victim)); }
        public void setStyle(core.game.node.entity.combat.CombatStyle style) { W.emit("combatStyle", W.label(owner), style.name()); }
    }
    public static final class Locks {
        private final Entity owner;
        Locks(Entity owner) { this.owner = owner; }
        public void lockMovement(int ticks) { W.emit("lockMovement", W.label(owner), ticks); }
    }
    public static final class WalkingQueue {
        private final Entity owner;
        WalkingQueue(Entity owner) { this.owner = owner; }
        public void reset() { W.emit("walkReset", W.label(owner)); }
    }
}
