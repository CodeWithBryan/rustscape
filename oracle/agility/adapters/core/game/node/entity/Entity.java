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
    public void setLocation(Location location) { oracle.W.emit("set_location", oracle.W.label(this), oracle.W.loc(location)); }
    public boolean animate(Animation animation) {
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
    public Animator getAnimator() { return animator; }
    public ImpactHandler getImpactHandler() { return impactHandler; }
    public UpdateMasks getUpdateMasks() { return updateMasks; }
    public WalkingQueue getWalkingQueue() { return walkingQueue; }
    public Properties getProperties() { return properties; }
    public final class Locks {
        public void lockTeleport(int ticks) { oracle.W.emit("lock_teleport", oracle.W.label(Entity.this), ticks); }
    }
    private final Locks locks = new Locks();
    public Locks getLocks() { return locks; }
    public void lock() { oracle.W.emit("lock", oracle.W.label(this)); }
    public void lock(int ticks) { oracle.W.emit("lock_for", oracle.W.label(this), ticks); }
    public void unlock() { oracle.W.emit("unlock", oracle.W.label(this)); }
    public void faceLocation(Location location) { oracle.W.emit("face", oracle.W.label(this), oracle.W.loc(location)); }
}
