package content.minigame.blastfurnace;
import core.game.node.entity.player.Player;
/** Adapter: BlastFurnace.enter, recorded (not reached by this corpus). */
public final class BlastFurnace {
    public static void enter(Player player, boolean feePaid) { oracle.W.emit("blastFurnaceEnter", feePaid); }
}
