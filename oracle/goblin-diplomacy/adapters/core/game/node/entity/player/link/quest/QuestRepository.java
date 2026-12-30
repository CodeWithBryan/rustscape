package core.game.node.entity.player.link.quest;
import content.data.Quests;
/** Adapter: getQuest answers the quest object of the constant (a map read, not recorded). */
public final class QuestRepository {
    private final Quest diplomacy = new Quest("stage", "GOBLIN_DIPLOMACY");
    private final Quest tribe = new Quest("tlt", "THE_LOST_TRIBE");
    public Quest getQuest(Quests quest) { return quest == Quests.GOBLIN_DIPLOMACY ? diplomacy : tribe; }
}
