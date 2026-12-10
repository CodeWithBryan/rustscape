package core.game.node.entity.combat;

import core.game.node.entity.Entity;
import oracle.W;

/** Adapter: the magic impact records itself. */
public class MagicSwingHandler extends CombatSwingHandler {
    @Override public void impact(Entity entity, Entity victim, BattleState state) { W.emit("magicImpact", entity.name, victim.name); }
}
