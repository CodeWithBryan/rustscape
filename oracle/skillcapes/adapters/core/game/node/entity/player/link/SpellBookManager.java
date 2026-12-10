package core.game.node.entity.player.link;
/** Adapter: the shapes the magic cape's dialogue names. */
public final class SpellBookManager {
    public enum SpellBook {
        MODERN(192), ANCIENT(193), LUNAR(430);
        private final int interfaceId;
        SpellBook(int id) { interfaceId = id; }
        public int getInterfaceId() { return interfaceId; }
        public static SpellBook forInterface(int id) { for (SpellBook b : values()) if (b.interfaceId == id) return b; return null; }
    }
    public enum SpellbookChangeSource { MAGIC_CAPE_PERK }
    public int getSpellBook() { return 192; }
    public void setSpellBook(SpellBook book) {}
}
