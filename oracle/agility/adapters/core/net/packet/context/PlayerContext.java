package core.net.packet.context;
import core.game.node.entity.player.Player;
// The player context of a packet: its player.
public class PlayerContext {
    private final Player player;
    public PlayerContext(Player player) { this.player = player; }
    public Player getPlayer() { return player; }
}
