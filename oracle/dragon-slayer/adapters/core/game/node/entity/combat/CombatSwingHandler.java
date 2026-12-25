package core.game.node.entity.combat;
import core.game.node.Node;
import core.game.node.entity.Entity;
import core.game.node.entity.combat.equipment.ArmourSet;
/** Adapter (compile-only): the swing handler's members the two NPC classes' handlers override or call. */
public abstract class CombatSwingHandler {
    private final CombatStyle type;
    public CombatSwingHandler(CombatStyle type) { this.type = type; }
    public CombatStyle getType() { return type; }
    private static RuntimeException no() { return new IllegalStateException("not modelled"); }
    public InteractionType canSwing(Entity entity, Entity victim) { throw no(); }
    public int swing(Entity entity, Entity victim, BattleState state) { throw no(); }
    public void visualize(Entity entity, Entity victim, BattleState state) { throw no(); }
    public void visualizeImpact(Entity entity, Entity victim, BattleState state) { throw no(); }
    public void adjustBattleState(Entity entity, Entity victim, BattleState state) { throw no(); }
    public int calculateAccuracy(Entity entity) { throw no(); }
    public int calculateDefence(Entity victim, Entity attacker) { throw no(); }
    public int calculateHit(Entity entity, Entity victim, double modifier) { throw no(); }
    public void impact(Entity entity, Entity victim, BattleState state) { throw no(); }
    public ArmourSet getArmourSet(Entity e) { throw no(); }
    public double getSetMultiplier(Entity e, int skillId) { throw no(); }
    public int getCombatDistance(Entity e, Entity v, int rawDistance) { throw no(); }
    public boolean isAccurateImpact(Entity entity, Entity victim) { throw no(); }
    public static boolean isProjectileClipped(Node entity, Node victim, boolean checkClose) { throw no(); }
}
