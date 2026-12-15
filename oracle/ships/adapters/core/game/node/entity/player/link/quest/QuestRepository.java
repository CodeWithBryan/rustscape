package core.game.node.entity.player.link.quest;
import content.data.Quests;
import oracle.W;
/** Adapter: a quest's stage from the case's "quests" (name -> stage, 0 when absent); complete is stage 100. */
public final class QuestRepository {
    public boolean isComplete(Quests quest) {
        W.emit("questComplete", quest.name());
        return W.entry("quests", quest.name()) == 100;
    }
    public Quest getQuest(Quests quest) { return new Quest(quest); }
}
