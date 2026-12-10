package core.game.node.entity.player.link;
import content.data.Quests;
import oracle.W;
/** Adapter: the declared quest points and completions. */
public final class QuestRepository {
    public int getPoints() { W.emit("questPoints"); return W.number("questPoints"); }
    public boolean isComplete(Quests quest) { W.emit("isComplete", quest.name()); return W.flag("complete"); }
}
