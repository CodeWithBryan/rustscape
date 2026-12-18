package core.net.packet.context;

import core.game.node.entity.player.Player;

/** Adapter: the context's player and state. */
public final class MinimapStateContext {
    private final Player player;
    private final int state;

    public MinimapStateContext(Player player, int state) {
        this.player = player;
        this.state = state;
    }

    public Player getPlayer() {
        return player;
    }

    public int getState() {
        return state;
    }
}
