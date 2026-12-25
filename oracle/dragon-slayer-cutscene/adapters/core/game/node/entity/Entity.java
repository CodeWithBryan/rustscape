package core.game.node.entity;
import core.game.node.Node;
import core.game.world.map.Location;
import core.game.world.update.flag.context.Animation;
import oracle.W;
/** Adapter: every entity call DragonSlayerCutscene and DSNedDialogue make is recorded with the entity's label. */
public abstract class Entity extends Node {
    public Location getLocation() { throw new UnsupportedOperationException("not modelled"); }
    public void face(Entity entity) { W.emit("face", W.label(this), W.label(entity)); }
    public void faceLocation(Location l) { W.emit("faceLocation", W.label(this), l.getX(), l.getY(), l.getZ()); }
    public boolean animate(Animation a) { W.emit("animate", W.label(this), a.getId(), a.getDelay(), a.getPriority().name()); return true; }
    public void lock() { W.emit("lock", W.label(this)); }
    public void lock(int ticks) { W.emit("lockTicks", W.label(this), ticks); }
    public void unlock() { W.emit("unlock", W.label(this)); }
    public final Locks getLocks() { return new Locks(this); }
    public final Properties getProperties() { return new Properties(this); }
    public final WalkingQueue getWalkingQueue() { return new WalkingQueue(this); }
    public final core.game.node.entity.combat.ImpactHandler getImpactHandler() { return new core.game.node.entity.combat.ImpactHandler(this); }
    public static final class Locks {
        private final Entity owner;
        Locks(Entity owner) { this.owner = owner; }
        public void lockMovement(int ticks) { W.emit("lockMovement", W.label(owner), ticks); }
        public void unlockMovement() { W.emit("unlockMovement", W.label(owner)); }
    }
    public static final class Properties {
        private final Entity owner;
        Properties(Entity owner) { this.owner = owner; }
        public void setTeleportLocation(Location l) {
            if (l == null) W.emit("teleport", W.label(owner), null);
            else W.emit("teleport", W.label(owner), W.list(l.getX(), l.getY(), l.getZ()));
        }
    }
    public static final class WalkingQueue {
        private final Entity owner;
        WalkingQueue(Entity owner) { this.owner = owner; }
        public void reset() { W.emit("walkingReset", W.label(owner)); }
    }
}
