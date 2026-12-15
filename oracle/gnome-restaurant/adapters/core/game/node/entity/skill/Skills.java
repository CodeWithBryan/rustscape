package core.game.node.entity.skill;
import core.game.node.entity.player.Player;
import oracle.W;
/** Adapter: the constants (pinned text), the level read (the case's "levels") and experience, recorded. */
public final class Skills {
    /* SKILL_CONSTANTS */
    private final Player player;
    public Skills(Player player) { this.player = player; }
    public int getLevel(int slot) {
        W.emit("level", player.index, slot);
        org.json.simple.JSONObject m = (org.json.simple.JSONObject) W.player(player.index).get("levels");
        Object v = m == null ? null : m.get(String.valueOf(slot));
        return v == null ? 1 : ((Number) v).intValue();
    }
    public void addExperience(int slot, double experience) {
        W.emit("addExperience", player.index, slot, W.bits(experience));
    }
}
