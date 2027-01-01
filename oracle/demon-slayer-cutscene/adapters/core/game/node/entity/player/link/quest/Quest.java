package core.game.node.entity.player.link.quest;
import core.game.node.entity.player.Player;
/** Adapter: the quest's getStage answers the case's "stage"; every call is recorded. */
public final class Quest {
    public int getStage(Player player) { oracle.W.emit("questStage"); return oracle.W.number("stage"); }
    public void start(Player player) { oracle.W.emit("questStart"); }
    public void finish(Player player) { oracle.W.emit("questFinish"); }
}
