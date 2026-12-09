package core.game.node.entity.combat;
import core.game.node.entity.Entity;
import core.game.node.entity.combat.equipment.SwitchAttack;
import oracle.W;
// MultiSwingHandler(meleeDistance, attacks...) as the titans subclass it: swing, isAccurateImpact(entity, victim),
// calculateHit and getCurrent().getStyle() record one event and answer from the case ("superSwing", "accurate",
// "maxHit", "currentStyle"). The handler's own body is world::dragonfire's (its own corpus).
public class MultiSwingHandler extends CombatSwingHandler {
    public MultiSwingHandler(boolean meleeDistance, SwitchAttack... attacks) { }
    @Override public int swing(Entity entity, Entity victim, BattleState state) {
        W.emit("super_swing", W.key(entity), W.key(victim));
        return W.number("superSwing", 1);
    }
    @Override public boolean isAccurateImpact(Entity entity, Entity victim) {
        W.emit("handler_accurate_impact", W.key(entity), W.key(victim));
        return W.flag("accurate");
    }
    public int calculateHit(Entity entity, Entity victim, double modifier) {
        W.emit("handler_calculate_hit", W.key(entity), W.key(victim), W.bits(modifier));
        return W.number("maxHit", 5);
    }
    public SwitchAttack getCurrent() { return new SwitchAttack(null, null); }
}
