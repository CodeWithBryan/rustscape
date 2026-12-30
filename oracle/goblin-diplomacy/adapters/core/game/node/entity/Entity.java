package core.game.node.entity;
import core.game.node.Node;
import core.game.world.map.Direction;
import core.game.world.map.Location;
import oracle.W;
/** Adapter: every entity call the Goblin Diplomacy classes make is recorded with the entity's label. */
public abstract class Entity extends Node {
    public void face(Entity entity) { W.emit("face", W.label(this), W.label(entity)); }
    public void faceLocation(Location l) { W.emit("faceLocation", W.label(this), l.getX(), l.getY(), l.getZ()); }
    public void setDirection(Direction d) { W.emit("setDirection", W.label(this), d.name()); }
    public void lock() { W.emit("lock", W.label(this)); }
    public final Properties getProperties() { return new Properties(this); }
    public static final class Properties {
        private final Entity owner;
        Properties(Entity owner) { this.owner = owner; }
        public void setTeleportLocation(Location l) { W.emit("teleport", W.label(owner), l.getX(), l.getY(), l.getZ()); }
    }
}
