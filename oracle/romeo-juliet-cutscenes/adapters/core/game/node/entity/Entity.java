package core.game.node.entity;
import core.game.node.Node;
import core.game.world.map.Direction;
import core.game.world.map.Location;
import core.game.world.update.flag.context.Animation;
import oracle.W;
/** Adapter: every entity call the Romeo & Juliet classes make is recorded with the entity's label. */
public abstract class Entity extends Node {
    public void face(Entity entity) { W.emit("face", W.label(this), W.label(entity)); }
    public void faceLocation(Location l) { W.emit("faceLocation", W.label(this), l.getX(), l.getY(), l.getZ()); }
    public void setDirection(Direction d) { W.emit("setDirection", W.label(this), d.name()); }
    public boolean animate(Animation a) {
        if (a == null) { W.emit("animate", W.label(this), null); return false; }
        W.emit("animate", W.label(this), a.getId(), a.getDelay(), a.getPriority().name());
        return true;
    }
    public void lock() { W.emit("lock", W.label(this)); }
    public final Locks getLocks() { return new Locks(this); }
    public final Properties getProperties() { return new Properties(this); }
    public final WalkingQueue getWalkingQueue() { return new WalkingQueue(this); }
    public static final class Locks {
        private final Entity owner;
        Locks(Entity owner) { this.owner = owner; }
        public void lockMovement(int ticks) { W.emit("lockMovement", W.label(owner), ticks); }
    }
    /** getDeathAnimation answers the case's "deathAnim" (absent or null: null), unrecorded. */
    public static final class Properties {
        private final Entity owner;
        Properties(Entity owner) { this.owner = owner; }
        public Animation getDeathAnimation() {
            Object id = W.state.get("deathAnim");
            return id == null ? null : new Animation(((Number) id).intValue());
        }
    }
    public static final class WalkingQueue {
        private final Entity owner;
        WalkingQueue(Entity owner) { this.owner = owner; }
        public void reset() { W.emit("walkingReset", W.label(owner)); }
        public void addPath(int x, int y) { W.emit("addPath", W.label(owner), x, y); }
    }
}
