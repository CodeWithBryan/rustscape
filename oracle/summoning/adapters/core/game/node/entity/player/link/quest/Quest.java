package core.game.node.entity.player.link.quest;
import core.game.node.entity.player.Player;
/** Adapter: getStage is recorded and answers the case's "stage". */
public final class Quest {
    public int getStage(Player player) { oracle.W.emit("questStage"); return oracle.W.number("stage"); }
    /** Compile-only (FluffyDialogue). */
    public void setStage(Player player, int stage) { throw new UnsupportedOperationException("not modelled"); }
}
