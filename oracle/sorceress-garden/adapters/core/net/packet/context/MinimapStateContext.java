package core.net.packet.context;
import core.game.node.entity.player.Player;
/** Adapter: the player and the state. */
public class MinimapStateContext {
    public final Player player;
    public final int state;
    public MinimapStateContext(Player player, int state) { this.player = player; this.state = state; }
}
