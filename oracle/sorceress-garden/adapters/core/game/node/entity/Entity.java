package core.game.node.entity;
import core.game.node.Node;
import core.game.node.entity.player.Player;
import core.game.world.update.flag.context.Animation;
import core.game.world.update.flag.context.Graphics;
import oracle.W;
/** Adapter: an entity of the recording world; its visual calls recorded with who made them. */
public abstract class Entity extends Node {
    public abstract Object who();
    public boolean animate(Animation animation) { W.emit("animate", who(), animation.getId()); return true; }
    public boolean graphics(Graphics graphics) { W.emit("graphics", who(), graphics.json()); return true; }
    public void face(Entity entity) { W.emit("face", who(), entity == null ? null : entity.who()); }
    public void faceTemporary(Entity entity, int ticks) { W.emit("faceTemporary", who(), entity == null ? null : entity.who(), ticks); }
    public void sendChat(String text) { W.emit("sendChat", who(), text); }
}
