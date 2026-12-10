package core.game.node.entity;
import core.game.world.map.Location;
import core.game.world.update.flag.context.Animation;
import core.game.world.update.flag.context.Graphics;
import oracle.W;
/** A declared entity: its location; face, animate and sendChat are recorded. */
public class Entity extends core.game.node.Node {
    public Location location = new Location(0, 0, 0);
    public Entity(String key, int id) { super(key, id); }
    public Location getLocation() { return location; }
    public boolean face(Entity entity) { W.emit("face", "@" + key, entity == null ? null : "@" + entity.key); return true; }
    public boolean animate(Animation animation) { W.emit("animateEntity", "@" + key, animation.id); return true; }
    public boolean graphics(Graphics graphics, int delay) { W.emit("graphics", "@" + key, graphics.id, delay); return true; }
    public void lock() { W.emit("lock", "@" + key); }
    public void unlock() { W.emit("unlock", "@" + key); }
    public boolean sendChat(String text) { W.emit("sendChat", "@" + key, text); return true; }
}
