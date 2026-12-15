package core.net.packet.context;
import core.game.node.entity.player.Player;
/** Adapter: the state. */
public final class MinimapStateContext {
    public final int state;
    public MinimapStateContext(Player player, int state) { this.state = state; }
}
