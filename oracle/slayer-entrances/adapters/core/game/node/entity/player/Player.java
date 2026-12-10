package core.game.node.entity.player;
import core.game.node.entity.Entity;
import core.game.world.map.Location;
import oracle.W;
/** Adapter: the player's teleport and messages, recorded. */
public final class Player extends Entity {
    @Override public int getId() { return 0; }
    @Override public Location getLocation() { return null; }
    public void teleport(Location location) { W.emit("teleport", W.tile(location)); }
    public void sendMessages(String... messages) { W.emit("messages", W.lines(messages)); }
}
