package core.game.node.entity.combat;
import core.game.node.entity.Entity;
import oracle.W;
// The melee base class a subclass extends: its canSwing and swing record one event (the native "super") and answer
// from the case ("superCanSwing", "superSwing").
public class MeleeSwingHandler extends CombatSwingHandler {
    public MeleeSwingHandler() { }
    @Override public InteractionType canSwing(Entity entity, Entity victim) {
        W.emit("super_can_swing", W.key(entity), W.key(victim));
        Object v = W.state.get("superCanSwing");
        return v == null ? InteractionType.STILL_INTERACT : InteractionType.valueOf((String) v);
    }
    @Override public int swing(Entity entity, Entity victim, BattleState state) {
        W.emit("super_swing", W.key(entity), W.key(victim));
        return W.number("superSwing", 1);
    }
}
