package core.game.node.entity;
import core.game.node.Node;
import core.game.node.entity.impl.PulseManager;
import core.game.node.entity.lock.ActionLocks;
import core.game.world.map.Location;
import oracle.W;
/** Adapter: the locks, the pulse manager and faceLocation (recorded). */
public abstract class Entity extends Node {
    private final ActionLocks locks = new ActionLocks();
    private final PulseManager pulseManager = new PulseManager();
    public ActionLocks getLocks() { return locks; }
    public PulseManager getPulseManager() { return pulseManager; }
    public boolean animate(core.game.world.update.flag.context.Animation animation) { W.emit("animate", animation.getId()); return true; }
    public void lock(int ticks) { W.emit("lock", ticks); }
    public void lock() { W.emit("lock"); }
    public void unlock() { W.emit("unlock"); }
    public boolean faceLocation(Location location) { W.emit("faceLocation", W.tile(location)); return true; }
}
