package core.game.node.entity;

import core.game.world.map.Location;
import oracle.W;

/** Adapter: the Entity members RockCrabNPC reaches; flags come from the case, effects are recorded by name. */
public abstract class Entity {
    public final String name;
    protected Location location;
    protected Entity(String name, Location location) { this.name = name; this.location = location; }
    public Location getLocation() { W.emit("location", name); return location; }
    public void moveTo(Location l) { location = l; }
    public boolean inCombat() { boolean v = W.flag(name, "inCombat"); W.emit("inCombat", name, v); return v; }
    public boolean isInvisible() { boolean v = W.flag(name, "invisible"); W.emit("invisible", name, v); return v; }
    public void handleTickActions() { W.emit("superTick", name); }
    private final Queue queue = new Queue();
    public Queue getWalkingQueue() { return queue; }
    public final class Queue {
        public void reset() { W.emit("walkReset", name); }
    }
}
