package core.game.node.entity;
import core.game.node.Node;
import oracle.W;
/** Adapter: an entity of the recording world; its visual calls recorded with who made them. */
public abstract class Entity extends Node {
    public abstract Object who();
    public void sendChat(String text) { W.emit("sendChat", who(), text); }
    public void face(Entity entity) { W.emit("face", who(), entity == null ? null : entity.who()); }
}
