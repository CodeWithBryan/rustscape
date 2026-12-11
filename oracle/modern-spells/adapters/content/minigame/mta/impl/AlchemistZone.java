package content.minigame.mta.impl;
import core.game.node.item.Item;
import oracle.W;
/** Adapter: the members MTAListeners reads. COINS is the original's; each item's cost is a plain read of the
 *  case's "costs" (by ordinal); freeConvert is set from the case's "free" before each case runs. */
public final class AlchemistZone {
    public static final Item COINS = new Item(8890);
    public static AlchemistItem freeConvert;
    public enum AlchemistItem {
        LEATHER_BOOTS(new Item(6893)), ADAMANT_KITESHIELD(new Item(6894)), ADAMANT_HELM(new Item(6895)), EMERALD(new Item(6896)), RUNE_LONGSWORD(new Item(6897));
        private final Item item;
        AlchemistItem(Item item) { this.item = item; }
        public static AlchemistItem forItem(int id) {
            for (AlchemistItem item : values()) {
                if (item.getItem().getId() == id) {
                    return item;
                }
            }
            return null;
        }
        public Item getItem() { return item; }
        public int getCost() { return ((Number) W.array("costs").get(ordinal())).intValue(); }
    }
}
