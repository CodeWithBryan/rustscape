package core.game.node.entity.player.link.quest;
import content.data.Quests;
import core.game.node.entity.player.Player;
import oracle.W;
/** Adapter: a quest's stage from the case's "quests". */
public final class Quest {
    private final Quests quest;
    public Quest(Quests quest) { this.quest = quest; }
    public int getStage(Player player) {
        W.emit("questStage", quest.name());
        return W.entry("quests", quest.name());
    }
}
