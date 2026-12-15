package core.game.node.entity.player.link.quest;
import content.data.Quests;
import core.game.node.entity.player.Player;
import oracle.W;
/** Adapter: a quest's stage read and written, recorded, from the player's declared "questStage" (0 without one). */
public final class Quest {
    private final Quests quest;
    public Quest(Quests quest) { this.quest = quest; }
    public int getStage(Player player) {
        W.emit("questStage", player.index, quest.name());
        Object v = W.player(player.index).get("questStage");
        return v == null ? 0 : ((Number) v).intValue();
    }
    @SuppressWarnings("unchecked")
    public void setStage(Player player, int stage) {
        W.emit("setQuestStage", player.index, quest.name(), stage);
        W.player(player.index).put("questStage", (long) stage);
    }
}
