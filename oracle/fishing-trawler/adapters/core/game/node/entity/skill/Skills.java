package core.game.node.entity.skill;

import oracle.W;

/** Adapter: the Fishing level the case declares ("fishing" of the player); addExperience records. */
public final class Skills {
    public static final int FISHING = 10;
    private final core.game.node.entity.player.Player player;
    public Skills(core.game.node.entity.player.Player player) { this.player = player; }
    public int getLevel(int skill) { return player.fishing; }
    public void addExperience(int skill, double experience) { W.emit("xp", player.name, skill, W.bits(experience)); }
}
