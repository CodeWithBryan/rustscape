package core.game.node.entity.player.link.quest;
import core.game.node.entity.player.Player;
/** Adapter: one quest object per constant; getStage answers the case's stage ("stage" for Goblin Diplomacy, "tlt" for
 * The Lost Tribe); every call is recorded and setStage writes the stage. */
public final class Quest {
    private final String key, name;
    Quest(String key, String name) { this.key = key; this.name = name; }
    public int getStage(Player player) { oracle.W.emit("questStage", name); return oracle.W.number(key); }
    @SuppressWarnings("unchecked")
    public void setStage(Player player, int stage) { oracle.W.emit("setQuestStage", name, stage); oracle.W.state.put(key, (long) stage); }
    public void start(Player player) { oracle.W.emit("questStart", name); }
    public void finish(Player player) { oracle.W.emit("questFinish", name); }
}
