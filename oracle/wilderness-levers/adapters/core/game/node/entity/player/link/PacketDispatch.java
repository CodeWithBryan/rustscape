package core.game.node.entity.player.link;
import oracle.W;
/** Adapter: sendMessage recorded; sendMessages keeps its body; the ticked message records its ticks. */
public final class PacketDispatch {
    public void sendMessage(String message) { W.emit("message", message); }
    public void sendMessages(final String... messages) {
        for (String message : messages) {
            sendMessage(message);
        }
    }
    public void sendMessage(final String message, int ticks) { W.emit("messageLater", message, ticks); }
}
