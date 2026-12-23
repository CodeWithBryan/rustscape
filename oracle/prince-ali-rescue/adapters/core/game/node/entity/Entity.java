package core.game.node.entity;
import core.game.node.Node;
import core.game.world.map.Location;
import core.game.world.update.flag.context.Animation;
import oracle.W;
/** Adapter: an entity of the recording world; its visual calls recorded with who made them. */
public abstract class Entity extends Node {
    public abstract Object who();
    public boolean animate(Animation animation) { W.emit("animate", who(), animation.getId()); return true; }
    public void faceLocation(Location location) { W.emit("faceLocation", who(), W.loc(location)); }
    public void sendChat(String text) { W.emit("sendChat", who(), text); }
}
