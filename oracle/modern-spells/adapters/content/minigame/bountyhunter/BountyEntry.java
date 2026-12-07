package content.minigame.bountyhunter;
import core.game.node.entity.player.Player;
/** Adapter: an entry's target: another player at the case's tile, or null. */
public final class BountyEntry {
    private final Object at;
    BountyEntry(Object at) { this.at = at; }
    public Player getTarget() { return at == null ? null : new Player(7, at); }
}
