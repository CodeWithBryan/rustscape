package core.game.node.entity.impl;
import core.game.node.entity.player.Player;
import oracle.W;
/** Adapter: the two WalkingQueue calls, recorded. */
public final class WalkingQueue {
    private final Player player;
    public WalkingQueue(Player player) { this.player = player; }
    public void reset() { W.emit("walkReset", player.index); }
    public void addPath(int x, int y) { W.emit("addPath", player.index, x, y); }
}
