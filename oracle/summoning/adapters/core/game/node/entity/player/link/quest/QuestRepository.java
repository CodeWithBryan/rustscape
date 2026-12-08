package core.game.node.entity.player.link.quest;
import content.data.Quests;
/** Adapter: getQuest answers the one quest object (not recorded: a map read). */
public final class QuestRepository {
    private final Quest quest = new Quest();
    public Quest getQuest(Quests quest) { return this.quest; }
}
