package core.game.node.entity.player.link;
import core.game.node.entity.player.Player;
import oracle.W;
/** Adapter: resetInterface, recorded. */
public final class PacketDispatch {
    private final Player player;
    public PacketDispatch(Player player) { this.player = player; }
    public void resetInterface(int id) { W.emit("resetInterface", player.index, id); }
}
