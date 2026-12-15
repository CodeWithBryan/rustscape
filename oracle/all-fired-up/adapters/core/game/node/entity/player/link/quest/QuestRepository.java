package core.game.node.entity.player.link.quest;

import content.data.Quests;
import core.game.node.entity.player.Player;
import oracle.W;

/**
 * Adapter: the player's quest stages ("quests" by Quests ordinal, 0 when absent) with QuestRepository's getStage,
 * isComplete (stage >= 100), hasStarted (stage > 0), getQuest and setStage (monotonic: a lower or equal stage
 * records the warning and keeps the old one).
 */
public final class QuestRepository {
    private final Player player;
    public QuestRepository(Player player) { this.player = player; }
    public int getStage(Quests quest) { return player.quests.getOrDefault(quest.ordinal(), 0); }
    public boolean isComplete(Quests quest) { return getStage(quest) >= 100; }
    public boolean hasStarted(Quests quest) { return getStage(quest) > 0; }
    public Quest getQuest(Quests quest) { return new Quest(quest); }
    public void setStage(Quest quest, int stage) {
        int old = getStage(quest.quest);
        if (old < stage) {
            W.emit("questStage", player.name, quest.quest.name(), stage);
            player.quests.put(quest.quest.ordinal(), stage);
        } else {
            W.emit("questStageWarning", player.name, quest.quest.name(), old, stage);
        }
    }
    public void syncronizeTab(Player p) { W.emit("syncTab", p.name); }
}
