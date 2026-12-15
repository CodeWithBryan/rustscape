package core.game.node.entity;
import core.game.node.Node;
import core.game.world.map.Location;
import core.game.world.update.flag.context.Animation;
import core.game.world.update.flag.context.Graphics;
import oracle.W;
/** Adapter: every entity call FluffyCutscene and FluffyDialogue make is recorded with the entity's label. */
public abstract class Entity extends Node {
    public Location getLocation() { throw new UnsupportedOperationException("not modelled"); }
    public void face(Entity entity) { W.emit("face", W.label(this), W.label(entity)); }
    public void faceLocation(Location l) { W.emit("faceLocation", W.label(this), l.getX(), l.getY(), l.getZ()); }
    public void faceTemporary(Entity entity, int ticks) { W.emit("faceTemporary", W.label(this), W.label(entity), ticks); }
    public void sendChat(String message) { W.emit("chat", W.label(this), message); }
    public boolean graphics(Graphics g) { W.emit("graphics", W.label(this), g.getId(), g.getHeight(), g.getDelay()); return true; }
    public boolean animate(Animation a) { W.emit("animate", W.label(this), a.getId(), a.getDelay(), a.getPriority().name()); return true; }
    public void clear() { W.emit("clear", W.label(this)); }
    public void lock() { W.emit("lock", W.label(this)); }
    public void unlock() { W.emit("unlock", W.label(this)); }
    public final Locks getLocks() { return new Locks(this); }
    public static final class Locks {
        private final Entity owner;
        Locks(Entity owner) { this.owner = owner; }
        public void lockMovement(int ticks) { W.emit("lockMovement", W.label(owner), ticks); }
    }
}
