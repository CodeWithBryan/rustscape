package core.game.node.entity.combat;

import core.game.node.entity.Entity;

/** Adapter: the swing handler's members the pests' handlers override or call (not driven by this corpus). */
public class CombatSwingHandler {
    public InteractionType canSwing(Entity entity, Entity victim) { return InteractionType.NO_INTERACT; }
    public InteractionType isAttackable(Entity entity, Entity victim) { return InteractionType.STILL_INTERACT; }
    public static boolean isProjectileClipped(Entity entity, Entity victim, boolean checkClose) { return true; }
}
