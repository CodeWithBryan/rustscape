package core.game.node.entity.skill;
import core.game.node.entity.player.Player;
import oracle.W;
/** Adapter: the constants (pinned text), the static level read (the case's "static" levels) and experience, recorded. */
public final class Skills {
    /* SKILL_CONSTANTS */
    private final Player player;
    public Skills(Player player) { this.player = player; }
    public int getStaticLevel(int slot) {
        W.emit("staticLevel", player.index, slot);
        return W.lookupIn(W.player(player.index), "static", slot, 1);
    }
    public void addExperience(int slot, double experience, boolean playerMod) {
        W.emit("addExperience", player.index, slot, W.bits(experience), playerMod);
    }
}
