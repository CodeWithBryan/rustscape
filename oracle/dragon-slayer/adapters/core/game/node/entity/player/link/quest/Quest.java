package core.game.node.entity.player.link.quest;
import content.data.Quests;
import core.game.node.entity.player.Player;
import core.plugin.Plugin;
import oracle.W;
/**
 * Adapter: a quest's stage read and written (Quest.getStage and Quest.setStage, the repository's getStage and
 * monotonic setStage), recorded, from the player's declared "questStage" (0 without one). The journal, finish and
 * line members are compile-only: DragonSlayer's own corpus is the quests one.
 */
public class Quest implements Plugin<Object> {
    public static final String RED = "<col=8A0808>";
    public static final String BLUE = "<col=08088A>";
    private final Quests quest;
    public Quest(Quests quest) { this.quest = quest; }
    public Quest(Quests quest, int index, int buttonId, int questPoints, int... configs) { this.quest = quest; }
    public Quests getQuest() { return quest; }
    public int getStage(Player player) {
        W.emit("questStage", player.index, quest.name());
        Object v = W.player(player.index).get("questStage");
        return v == null ? 0 : ((Number) v).intValue();
    }
    @SuppressWarnings("unchecked")
    public void setStage(Player player, int stage) {
        W.emit("setQuestStage", player.index, quest.name(), stage);
        Object v = W.player(player.index).get("questStage");
        if ((v == null ? 0 : ((Number) v).intValue()) < stage) W.player(player.index).put("questStage", (long) stage);
    }
    public void drawJournal(Player player, int stage) { throw new IllegalStateException("not modelled"); }
    public void finish(Player player) { throw new IllegalStateException("not modelled"); }
    public void line(Player player, String message, int line) { throw new IllegalStateException("not modelled"); }
    @Override public Quest newInstance(Object arg) throws Throwable { return this; }
    @Override public Object fireEvent(String identifier, Object... args) { return null; }
}
