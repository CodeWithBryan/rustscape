package core.game.node.entity.combat;
import core.game.node.entity.Entity;
import oracle.W;
// A style's singleton handler: isAccurateImpact and canSwing record one event and answer from the case
// ("accurate"; "magicCanSwing", an InteractionType name, STILL_INTERACT when undeclared).
public class CombatSwingHandler {
    private final CombatStyle style;
    CombatSwingHandler(CombatStyle style) { this.style = style; }
    protected CombatSwingHandler() { this.style = null; }
    public boolean isAccurateImpact(Entity entity, Entity victim) {
        W.emit("accurate_impact", style.name(), W.key(entity), W.key(victim));
        return W.flag("accurate");
    }
    public InteractionType canSwing(Entity entity, Entity victim) {
        W.emit(style.name().toLowerCase() + "_can_swing", W.key(entity), W.key(victim));
        Object v = W.state.get(style.name().toLowerCase() + "CanSwing");
        return v == null ? InteractionType.STILL_INTERACT : InteractionType.valueOf((String) v);
    }
    public int swing(Entity entity, Entity victim, BattleState state) { throw new UnsupportedOperationException(); }
    public CombatStyle getType() { return style; }
}
