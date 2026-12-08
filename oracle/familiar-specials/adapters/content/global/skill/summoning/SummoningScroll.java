package content.global.skill.summoning;
// The scroll constant PackYakNPC names, with its item id spliced from the pinned SummoningScroll.java.
public enum SummoningScroll {
    WINTER_STORAGE_SCROLL(/* WINTER_STORAGE_ITEM */);
    private final int itemId;
    SummoningScroll(int itemId) { this.itemId = itemId; }
    public int getItemId() { return itemId; }
}
