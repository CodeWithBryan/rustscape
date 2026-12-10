package core.game.node.entity.player.link;
import oracle.W;
public final class PacketDispatch {
    public void sendMessage(String message) { W.emit("packetMessage", message); }
}
