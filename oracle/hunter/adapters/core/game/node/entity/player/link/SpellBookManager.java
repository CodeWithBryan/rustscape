package core.game.node.entity.player.link;
import oracle.W;
/** Adapter: the case's declared spell book interface ("book", modern when absent). */
public final class SpellBookManager {
    public int getSpellBook() {
        Object v = W.state.get("book");
        int book = v == null ? SpellBook.MODERN.getInterfaceId() : ((Number) v).intValue();
        W.emit("spellBook", book);
        return book;
    }
    public enum SpellBook {
        /* SPELL_BOOKS */;
        private final int interfaceId;
        SpellBook(int interfaceId) { this.interfaceId = interfaceId; }
        public int getInterfaceId() { return interfaceId; }
    }
}
