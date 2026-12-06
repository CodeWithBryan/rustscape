package core.game.node.entity.player.link;
import oracle.W;
/** Adapter: the declared spell book; MODERN's interface id is the pinned 192. */
public final class SpellBookManager {
    public enum SpellBook {
        MODERN(192), ANCIENT(193), LUNAR(430);
        private final int interfaceId;
        SpellBook(int id) { this.interfaceId = id; }
        public int getInterfaceId() { return interfaceId; }
    }
    public int getSpellBook() { W.emit("spellBook"); return W.number("spellBook"); }
}
