package core.game.node.entity.player.link.quest;
import content.data.Quests;
/** Adapter: getQuest answers the one quest object (a map read, not recorded). */
public final class QuestRepository {
    private final Quest quest = new Quest();
    public Quest getQuest(Quests quest) { return this.quest; }
}
