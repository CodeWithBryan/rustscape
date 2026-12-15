package core.game.node.entity;

import core.game.world.map.Location;
import core.game.world.update.flag.context.Animation;
import oracle.W;

/** Adapter: the Entity members the beacon classes reach; every call records itself under the entity's name. */
public abstract class Entity extends core.game.node.Node {
    public final String name;
    protected Location location;
    protected Entity(String name, Location location) { this.name = name; this.location = location; }
    @Override public Location getLocation() { return location; }
    public void lock(int ticks) { W.emit("lock", name, ticks); }
    public final Animator animator = new Animator();
    public Animator getAnimator() { return animator; }
    public final class Animator {
        public boolean animate(Animation a) { W.emit("animate", name, a.getId()); return true; }
    }
}
