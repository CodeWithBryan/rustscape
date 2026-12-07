package core.net.packet.context;
// The context: its player and state.
public final class MinimapStateContext {
    private final core.game.node.entity.player.Player player;
    private final int state;
    public MinimapStateContext(core.game.node.entity.player.Player player, int state) { this.player = player; this.state = state; }
    public core.game.node.entity.player.Player getPlayer() { return player; }
    public int getState() { return state; }
}
