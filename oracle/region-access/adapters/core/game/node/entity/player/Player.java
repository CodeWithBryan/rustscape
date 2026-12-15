package core.game.node.entity.player;
import core.game.node.entity.Entity;
import core.game.node.entity.player.link.PacketDispatch;
import core.game.world.map.Location;
import oracle.W;
/** Adapter: the player's location and attributes from the case's state, its calls recorded. */
public final class Player extends Entity {
    private final PacketDispatch dispatch = new PacketDispatch();
    private final core.game.node.entity.skill.Skills skills = new core.game.node.entity.skill.Skills();
    public core.game.node.entity.skill.Skills getSkills() { return skills; }
    @Override public int getId() { return 0; }
    @Override public Location getLocation() { return W.player(); }
    public PacketDispatch getPacketDispatch() { return dispatch; }
    @SuppressWarnings("unchecked")
    public <T> T getAttribute(String key, T fallback) {
        W.emit("getAttribute", key);
        Object v = W.attribute(key);
        return v == null ? fallback : (T) v;
    }
    public void setAttribute(String key, Object value) { W.emit("setAttribute", key, value); W.setAttribute(key, value); }
    public void removeAttribute(String key) { W.emit("removeAttribute", key); W.setAttribute(key, null); }
}
