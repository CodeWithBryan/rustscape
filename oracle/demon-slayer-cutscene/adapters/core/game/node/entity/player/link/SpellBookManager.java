package core.game.node.entity.player.link;
import core.game.node.entity.combat.spell.CombatSpell;
/** Adapter: SpellBook.MODERN.getSpell(id) answers the spell of that id (a registry read, not recorded). */
public final class SpellBookManager {
    public enum SpellBook {
        MODERN;
        public CombatSpell getSpell(int id) { return new CombatSpell(id); }
    }
}
