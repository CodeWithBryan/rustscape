package core.game.node.entity.player.link;
/** Adapter (compile-only): the modern book's getSpell. */
public final class SpellBookManager {
    public enum SpellBook {
        MODERN;
        public Object getSpell(int buttonId) { throw new IllegalStateException("not modelled"); }
    }
}
