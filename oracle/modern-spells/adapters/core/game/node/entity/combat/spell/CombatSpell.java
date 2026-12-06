package core.game.node.entity.combat.spell;
import core.game.node.Node;
import core.game.node.entity.Entity;
/** Adapter: the class MagicSpell names (its instanceof and the autocast spell's id); none is cast here. */
public abstract class CombatSpell extends MagicSpell {
    public static CombatSpell withId(int id) {
        CombatSpell spell = new CombatSpell() {
            @Override public boolean cast(Entity entity, Node target) { throw new IllegalStateException("not covered"); }
            @Override public core.plugin.Plugin<SpellType> newInstance(SpellType arg) { return this; }
        };
        spell.setSpellId(id);
        return spell;
    }
}
