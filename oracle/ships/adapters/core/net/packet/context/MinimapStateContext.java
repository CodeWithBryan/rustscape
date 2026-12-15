package core.net.packet.context;
import core.game.node.entity.player.Player;
/** Adapter: the state sent. */
public class MinimapStateContext implements core.net.packet.Context {
    private final int state;
    public MinimapStateContext(Player player, int state) { this.state = state; }
    public int getState() { return state; }
}
