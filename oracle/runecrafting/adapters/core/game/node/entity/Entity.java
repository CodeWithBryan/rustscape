package core.game.node.entity;
import core.game.node.Node;
import core.game.world.map.Location;
import core.game.world.update.flag.context.Animation;
import core.game.world.update.flag.context.Graphics;
import oracle.W;
/** Adapter: the calls content makes on an entity, recorded under the entity's label. */
public abstract class Entity extends Node {
    protected abstract String label();
    public void lock(int ticks) { W.emit("lock", label(), ticks); }
    public void unlock() { W.emit("unlock", label()); }
    public boolean animate(Animation animation) {
        W.emit("animate", label(), animation.getId(), animation.getPriority().name());
        return true;
    }
    public boolean graphics(Graphics graphics) {
        W.emit("graphics", label(), graphics.getId(), graphics.getHeight());
        return true;
    }
    public void teleport(Location location) { W.emit("teleport", label(), location.json()); }
    public int size() { return 1; }
    public core.game.node.entity.player.Player asPlayer() { return (core.game.node.entity.player.Player) this; }
    public Properties getProperties() { return new Properties(label()); }
    public static final class Properties {
        private final String label;
        Properties(String label) { this.label = label; }
        public void setTeleportLocation(Location location) { W.emit("teleport", label, location.json()); }
        public Location getTeleportLocation() { return null; }
    }
}
