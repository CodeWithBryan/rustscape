package core.game.node.entity;
import core.game.node.Node;
import core.game.node.entity.impl.Animator;
import core.game.node.entity.impl.PulseManager;
import core.game.node.entity.impl.WalkingQueue;
import core.game.world.map.Location;
import core.game.world.update.flag.context.Animation;
import core.game.world.update.flag.context.Graphics;
import oracle.W;
/** Adapter: the entity calls the hunter sources make, recorded with the entity's label. */
public abstract class Entity extends Node {
    private final Animator animator = new Animator(this);
    private final WalkingQueue walking = new WalkingQueue(this);
    private final PulseManager pulses = new PulseManager(this);
    private final Properties properties = new Properties(this);
    public final core.game.node.entity.skill.Skills skills = new core.game.node.entity.skill.Skills(this);
    public Entity(String name, Location location) { super(name, location); }
    public void lock(int time) { W.emit("lock", W.label(this), time); }
    /** lock(): ActionLocks.lock(Integer.MAX_VALUE - GameWorld.getTicks()). */
    public void lock() { W.emit("lockForever", W.label(this)); }
    public void unlock() { W.emit("unlock", W.label(this)); }
    public void moveStep() { W.emit("moveStep", W.label(this)); }
    public boolean faceLocation(Location location) { W.emit("face", W.label(this), W.loc(location)); return true; }
    public boolean animate(Animation animation) { W.emit("animate", W.label(this), animation.getId(), animation.getPriority().name()); return true; }
    public boolean graphics(Graphics graphics) { W.emit("graphics", W.label(this), graphics.getId()); return true; }
    public boolean visualize(Animation animation, Graphics graphics) {
        W.emit("visualize", W.label(this), animation.getId(), graphics.getId());
        return true;
    }
    public boolean face(Entity entity) { W.emit("faceEntity", W.label(this), W.label(entity)); return true; }
    public boolean faceTemporary(Entity entity, int ticks) { W.emit("faceTemporary", W.label(this), W.label(entity), ticks); return true; }
    public void attack(Node node) { W.emit("attack", W.label(this), W.label(node)); }
    public void startDeath(Entity killer) { W.emit("startDeath", W.label(this), W.label(killer)); }
    public void removeAttribute(String key) { getAttributes().removeAttribute(key); }
    /** The original's body: attributes.setAttribute(key, attributes.getAttribute(key, 0) + amount). */
    public void incrementAttribute(String key, int amount) {
        getAttributes().setAttribute(key, getAttributes().getAttribute(key, 0) + amount);
    }
    public void incrementAttribute(String key) { incrementAttribute(key, 1); }
    public void finalizeDeath(Entity killer) { W.emit("finalizeDeath", W.label(this), W.label(killer)); }
    public Animator getAnimator() { return animator; }
    public WalkingQueue getWalkingQueue() { return walking; }
    public PulseManager getPulseManager() { return pulses; }
    public Properties getProperties() { return properties; }
    public core.game.node.entity.skill.Skills getSkills() { return skills; }
    public void setAttribute(String key, Object value) { getAttributes().setAttribute(key, value); }
    public <T> T getAttribute(String key, T fallback) { return getAttributes().getAttribute(key, fallback); }
    public <T> T getAttribute(String key) { return getAttributes().getAttribute(key); }
    public boolean isInvisible() { return false; }
    public <T> void hook(Class<T> event, core.game.event.EventHook<T> hook) { W.emit("hook", W.label(this), event.getSimpleName()); W.hooks.add(hook); }
    public static final class Properties {
        private final Entity owner;
        Properties(Entity owner) { this.owner = owner; }
        public Location getSpawnLocation() { return W.spawn(owner); }
        public void setTeleportLocation(Location location) { W.emit("teleport", W.label(owner), W.loc(location)); }
        /** The NPC's declared "teleport" location. */
        public Location getTeleportLocation() { W.emit("teleportLocation", W.label(owner)); return W.npcLocation(owner, "teleport"); }
        /** The player's declared spell ("spell"), null when none is declared. */
        public W.Spell getSpell() { Object v = W.state.get("spell"); W.emit("spell"); return v == null ? null : new W.Spell(((Number) v).intValue()); }
    }
}
