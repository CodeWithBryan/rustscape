package core.game.node.entity.skill;
import oracle.W;
import org.json.simple.JSONObject;
/** Adapter: the declared levels; experience recorded. */
public final class Skills {
    public static final int MAGIC = 6;
    private final String name;
    public Skills(String name) { this.name = name; }
    public boolean hasLevel(int skill, int level) {
        W.emit("hasLevel", name, skill, level);
        JSONObject levels = W.obj(W.player(name), "levels");
        return W.num(levels, String.valueOf(skill), skill == 3 ? 10 : 1) >= level;
    }
    public void addExperience(int skill, double amount, boolean playerMod) { W.emit("addExperience", name, skill, amount, playerMod); }
}
