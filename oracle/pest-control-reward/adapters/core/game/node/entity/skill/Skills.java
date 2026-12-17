package core.game.node.entity.skill;

/** Adapter: the skill ids and names (from Skills.java), and the levels the case declares (reads recorded). */
public final class Skills {
    public static final int ATTACK = 0, DEFENCE = 1, STRENGTH = 2, HITPOINTS = 3, RANGE = 4, PRAYER = 5, MAGIC = 6,
        COOKING = 7, WOODCUTTING = 8, FLETCHING = 9, FISHING = 10, FIREMAKING = 11, CRAFTING = 12, SMITHING = 13,
        MINING = 14, HERBLORE = 15, AGILITY = 16, THIEVING = 17, SLAYER = 18, FARMING = 19, RUNECRAFTING = 20,
        HUNTER = 21, CONSTRUCTION = 22, SUMMONING = 23;
    public static final String[] SKILL_NAME = { "Attack", "Defence", "Strength", "Hitpoints", "Ranged", "Prayer", "Magic", "Cooking", "Woodcutting", "Fletching", "Fishing", "Firemaking", "Crafting", "Smithing", "Mining", "Herblore", "Agility", "Thieving", "Slayer", "Farming", "Runecrafting", "Hunter", "Construction", "Summoning" };
    public int getStaticLevel(int slot) { return oracle.W.staticLevel(slot); }
    public int getLevel(int slot) { return oracle.W.level(slot); }
    public void addExperience(int slot, double experience) { oracle.W.emit("xp", slot, experience); }
}
