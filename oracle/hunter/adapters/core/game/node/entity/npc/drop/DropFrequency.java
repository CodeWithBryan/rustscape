package core.game.node.entity.npc.drop;
/** Adapter shell around the pinned frequencies and rates. */
public enum DropFrequency {
    ALWAYS, COMMON, UNCOMMON, RARE, VERY_RARE;
    /* DROP_RATES */
    public static int rate(DropFrequency frequency) { return RATES[frequency.ordinal()]; }
}
