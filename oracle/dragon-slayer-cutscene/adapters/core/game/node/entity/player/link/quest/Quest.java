package core.game.node.entity.player.link.quest;
import core.game.node.entity.player.Player;
/** Adapter: getStage answers the case's "stage"; both calls are recorded and setStage writes the stage. */
public final class Quest {
    public int getStage(Player player) { oracle.W.emit("questStage"); return oracle.W.number("stage"); }
    @SuppressWarnings("unchecked")
    public void setStage(Player player, int stage) { oracle.W.emit("setQuestStage", stage); oracle.W.state.put("stage", (long) stage); }
}
