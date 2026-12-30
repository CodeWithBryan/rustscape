package core.game.node.entity.player.link.quest;
import content.data.Quests;
import core.game.node.entity.player.Player;
/** Adapter: getQuest answers the one quest object (a map read, not recorded); syncronizeTab is recorded. */
public final class QuestRepository {
    private final Quest quest = new Quest();
    public Quest getQuest(Quests quest) { return this.quest; }
    public void syncronizeTab(Player player) { oracle.W.emit("syncTab"); }
}
