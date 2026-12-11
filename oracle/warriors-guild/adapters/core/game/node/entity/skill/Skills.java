package core.game.node.entity.skill;
import core.game.node.entity.player.Player;
import oracle.W;
import org.json.simple.JSONArray;
/** Adapter: a player's declared static levels and recorded experience; an NPC's declared `npcLife` [current, maximum]. */
public final class Skills {
    public static final int ATTACK = 0, DEFENCE = 1, STRENGTH = 2;
    private final Player player;
    public Skills(Player player) { this.player = player; }
    public int getStaticLevel(int skill) { return player.level(skill); }
    public void addExperience(int skill, double experience, boolean playerMod) {
        W.emit("addExperience", (long) player.idx, skill, W.bits(experience), playerMod);
    }
    public void addExperience(int skill, double experience) {
        W.emit("addExperience", (long) player.idx, skill, W.bits(experience), null);
    }
    public int getLifepoints() { return life(0); }
    public int getMaximumLifepoints() { return life(1); }
    private static int life(int i) {
        JSONArray a = (JSONArray) W.state.get("npcLife");
        return a == null ? 10 : ((Number) a.get(i)).intValue();
    }
}
