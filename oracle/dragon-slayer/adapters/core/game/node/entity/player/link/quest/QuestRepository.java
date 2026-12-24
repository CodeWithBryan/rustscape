package core.game.node.entity.player.link.quest;
import content.data.Quests;
import core.game.node.entity.player.Player;
/** Adapter: getQuest(quest), a recording quest of the case; getPoints compile-only. */
public final class QuestRepository {
    private final Player player;
    public QuestRepository(Player player) { this.player = player; }
    public Quest getQuest(Quests quest) { return new Quest(quest); }
    public int getPoints() { throw new IllegalStateException("not modelled"); }
}
