package core.net.packet.context;
/** Adapter: the player and the minimap state. */
public final class MinimapStateContext {
    private final core.game.node.entity.player.Player player;
    private final int state;
    public MinimapStateContext(core.game.node.entity.player.Player player, int state) { this.player = player; this.state = state; }
    public int getState() { return state; }
}
