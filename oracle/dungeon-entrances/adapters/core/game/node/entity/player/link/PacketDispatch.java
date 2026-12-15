package core.game.node.entity.player.link;
import oracle.W;
/** Adapter: the strings and messages sent, recorded. */
public final class PacketDispatch {
    public void sendString(String string, int interfaceId, int lineId) { W.emit("sendString", string, interfaceId, lineId); }
    public void sendMessage(String message) { W.emit("packetMessage", message); }
}
