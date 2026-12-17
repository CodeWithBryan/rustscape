package core.game.node.entity.combat.spell;

import core.game.node.entity.Entity;
import core.game.node.entity.combat.BattleState;
import core.game.node.entity.impl.Projectile;
import core.game.node.entity.player.link.SpellBookManager.SpellBook;
import core.game.world.update.flag.context.Animation;
import core.game.world.update.flag.context.Graphics;
import core.plugin.Plugin;

/** Adapter: the combat spell's constructor and getMaximumImpact. */
public abstract class CombatSpell implements Plugin<SpellType> {
    public CombatSpell(SpellType type, SpellBook book, int level, double baseExperience, int sound, int impactSound, Animation animation, Graphics start, Projectile projectile, Graphics end) { }
    public abstract int getMaximumImpact(Entity entity, Entity victim, BattleState state);
}
