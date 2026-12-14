package core.game.node.entity;

import core.game.world.map.Location;
import core.game.world.update.flag.context.Animation;
import oracle.W;

/** Adapter: the Entity members the trawler classes reach; every call records itself under the entity's name. */
public abstract class Entity extends core.game.node.Node {
    public final String name;
    protected Location location;
    protected Entity(String name, Location location) { this.name = name; this.location = location; }
    @Override public Location getLocation() { return location; }
    public void setLocation(Location l) { W.emit("setLocation", name, W.loc(l)); location = l; }
    public final Locks locks = new Locks();
    public Locks getLocks() { return locks; }
    public final Animator animator = new Animator();
    public Animator getAnimator() { return animator; }
    public final Properties properties = new Properties();
    public Properties getProperties() { return properties; }
    public void lock() { W.emit("lock", name); }
    public void unlock() { W.emit("unlock", name); }

    public final class Locks {
        public void lockTeleport(int ticks) { W.emit("lockTeleport", name, ticks); }
        public void unlockTeleport() { W.emit("unlockTeleport", name); }
        public void lockInteractions(int ticks) { W.emit("lockInteractions", name, ticks); }
    }
    public final class Animator {
        public boolean animate(Animation a) { W.emit("animate", name, a.getId()); return true; }
    }
    public final class Properties {
        private Location teleport;
        public Location getTeleportLocation() { return teleport; }
        public void setTeleportLocation(Location l) { W.emit("teleport", name, W.loc(l)); teleport = l; }
    }
}
