package core.game.node.entity.skill;

import oracle.W;

/** Adapter: the levels the case declares ("levels" of the player, by skill index; 1 when absent); addExperience records. */
public final class Skills {
    public static final int PRAYER = 5, CRAFTING = 12, SMITHING = 13, FIREMAKING = 11, CONSTRUCTION = 22, SUMMONING = 23;
    public static final String[] SKILL_NAME = { "Attack", "Defence", "Strength", "Hitpoints", "Ranged", "Prayer",
        "Magic", "Cooking", "Woodcutting", "Fletching", "Fishing", "Firemaking", "Crafting", "Smithing", "Mining",
        "Herblore", "Agility", "Thieving", "Slayer", "Farming", "Runecrafting", "Hunter", "Construction", "Summoning" };
    private final core.game.node.entity.player.Player player;
    public Skills(core.game.node.entity.player.Player player) { this.player = player; }
    public int getLevel(int skill) { return player.level(skill); }
    public int getStaticLevel(int skill) { return player.level(skill); }
    public void addExperience(int skill, double experience) { W.emit("xp", player.name, skill, W.bits(experience)); }
}
