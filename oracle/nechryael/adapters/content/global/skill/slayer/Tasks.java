package content.global.skill.slayer;

/** Tasks.NECHRYAELS with the original's NPC ids. */
public enum Tasks {
    NECHRYAELS(new int[] /* ORIGINAL_NECHRYAELS */);
    private final int[] npcs;
    Tasks(int[] npcs) { this.npcs = npcs; }
    public int[] getNpcs() { return npcs; }
}
