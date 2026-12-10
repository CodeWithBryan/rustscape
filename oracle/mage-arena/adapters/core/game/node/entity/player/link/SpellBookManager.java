package core.game.node.entity.player.link;

import core.game.node.entity.combat.spell.CombatSpell;

/** Adapter: SpellBook.MODERN's getSpell answers a spell carrying its id. */
public final class SpellBookManager {
    public enum SpellBook {
        MODERN;
        public CombatSpell getSpell(int id) { return new CombatSpell(id); }
    }
}
