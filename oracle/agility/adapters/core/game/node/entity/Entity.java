package core.game.node.entity;
import core.game.node.Node;
import core.game.node.entity.combat.ImpactHandler;
import core.game.node.entity.impl.Animator;
import core.game.node.entity.impl.WalkingQueue;
import core.game.world.map.Location;
import core.game.world.update.UpdateMasks;
import core.game.world.update.flag.context.Animation;
// The case's entity; every member the sources call is recorded.
public abstract class Entity extends Node {
    private final ImpactHandler impactHandler = new ImpactHandler(this);
    private final UpdateMasks updateMasks = new UpdateMasks(this);
    private final WalkingQueue walkingQueue = new WalkingQueue(this);
    private final Properties properties = new Properties(this);
    private final Animator animator = new Animator(this);
    private final core.game.node.entity.player.link.TeleportManager teleporter = new core.game.node.entity.player.link.TeleportManager(this);
    public core.game.node.entity.player.link.TeleportManager getTeleporter() { return teleporter; }
    public Entity() { super(null, null); }
    @Override public Location getLocation() {
        oracle.W.emit("location", oracle.W.label(this));
        return oracle.W.at();
    }
    public boolean isPlayer() { return this instanceof core.game.node.entity.player.Player; }
    public void setLocation(Location location) { oracle.W.emit("set_location", oracle.W.label(this), oracle.W.loc(location)); }
    public boolean animate(Animation animation) {
        // An animation's delay is recorded only when it has one.
        if (animation != null && animation.getDelay() != 0)
            oracle.W.emit("animate", oracle.W.label(this), oracle.W.anim(animation), animation.getDelay());
        else
            oracle.W.emit("animate", oracle.W.label(this), oracle.W.anim(animation));
        return true;
    }
    // Entity.animate(animation, delay) submits its own Pulse; recorded.
    public boolean animate(Animation animation, int delay) {
        oracle.W.emit("animate_after", oracle.W.label(this), oracle.W.anim(animation), delay);
        return true;
    }
    public boolean graphics(core.game.world.update.flag.context.Graphics graphics) {
        oracle.W.emit("graphics", oracle.W.label(this), graphics.getId());
        return true;
    }
    private final core.game.node.entity.impl.PulseManager pulseManager = new core.game.node.entity.impl.PulseManager();
    public core.game.node.entity.impl.PulseManager getPulseManager() { return pulseManager; }
    public Animator getAnimator() { return animator; }
    public ImpactHandler getImpactHandler() { return impactHandler; }
    public UpdateMasks getUpdateMasks() { return updateMasks; }
    public WalkingQueue getWalkingQueue() { return walkingQueue; }
    public Properties getProperties() { return properties; }
    // The entity's direction: set is recorded and kept, get recorded (the case's "facing" until set).
    private core.game.world.map.Direction facing;
    public void setDirection(core.game.world.map.Direction direction) {
        oracle.W.emit("set_direction", oracle.W.label(this), direction.name());
        facing = direction;
    }
    @Override public core.game.world.map.Direction getDirection() {
        oracle.W.emit("direction", oracle.W.label(this));
        if (facing != null) return facing;
        Object f = oracle.W.state.get("facing");
        return f == null ? null : core.game.world.map.Direction.valueOf((String) f);
    }
    // getAttribute(key, fail): the case's "attributes" by key, else fail; setAttribute is recorded.
    @SuppressWarnings("unchecked")
    public <T> T getAttribute(String key, T fail) {
        oracle.W.emit("attribute", oracle.W.label(this), key);
        Object all = oracle.W.state.get("attributes");
        Object v = all == null ? null : ((org.json.simple.JSONObject) all).get(key);
        if (v instanceof Boolean) return (T) v;
        return v == null ? fail : (T) (Object) ((Number) v).intValue();
    }
    public void removeAttribute(String key) {
        oracle.W.emit("remove_attribute", oracle.W.label(this), key);
        oracle.W.unstore(this, key);
    }
    public void setAttribute(String key, Object value) { oracle.W.emit("set_attribute", oracle.W.label(this), key, value); }
    public final class Locks {
        public boolean isMovementLocked() {
            oracle.W.emit("movement_locked", oracle.W.label(Entity.this));
            return Boolean.TRUE.equals(oracle.W.state.get("locked"));
        }
        public void lockTeleport(int ticks) { oracle.W.emit("lock_teleport", oracle.W.label(Entity.this), ticks); }
    }
    private final Locks locks = new Locks();
    public Locks getLocks() { return locks; }
    // Entity.teleport(location) is pinned: the properties' teleport location.
    public void teleport(Location location) { getProperties().setTeleportLocation(location); }
    // The checkImpact SalarinTwistedNPC overrides (never run).
    public void checkImpact(core.game.node.entity.combat.BattleState state) {}
    public void lock() { oracle.W.emit("lock", oracle.W.label(this)); }
    public void lock(int ticks) { oracle.W.emit("lock_for", oracle.W.label(this), ticks); }
    public void unlock() { oracle.W.emit("unlock", oracle.W.label(this)); }
    public void faceLocation(Location location) { oracle.W.emit("face", oracle.W.label(this), oracle.W.loc(location)); }
}
