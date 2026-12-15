package core.game.node.entity.player.link;
import oracle.W;
/** Adapter: game messages, recorded. */
public final class PacketDispatch {
    public void sendMessage(String message) { W.emit("message", message); }
}
