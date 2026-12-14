package core.game.node.entity.skill;
import core.game.node.entity.player.Player;
import oracle.W;
/** Adapter: the constants (pinned text) and the static level read, answered from the case's "static" levels. */
public final class Skills {
    /* SKILL_CONSTANTS */
    private final Player player;
    public Skills(Player player) { this.player = player; }
    public int getStaticLevel(int slot) {
        W.emit("staticLevel", player.index, slot);
        return W.lookupIn(W.player(player.index), "static", slot, 1);
    }
}
