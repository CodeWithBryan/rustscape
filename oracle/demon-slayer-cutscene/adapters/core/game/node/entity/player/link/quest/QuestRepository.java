package core.game.node.entity.player.link.quest;
import content.data.Quests;
/** Adapter: getQuest answers the quest object (a map read, not recorded), null where the case's "quest" is false. */
public final class QuestRepository {
    private final Quest quest = new Quest();
    public Quest getQuest(Quests q) { return Boolean.FALSE.equals(oracle.W.state.get("quest")) ? null : quest; }
}
