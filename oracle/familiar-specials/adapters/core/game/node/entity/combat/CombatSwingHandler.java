package core.game.node.entity.combat;
import core.game.node.entity.Entity;
import oracle.W;
public class CombatSwingHandler {
    private final CombatStyle style;
    CombatSwingHandler(CombatStyle style) { this.style = style; }
    public boolean isAccurateImpact(Entity entity, Entity victim) {
        W.emit("accurate_impact", style.name(), W.key(entity), W.key(victim));
        return W.flag("accurate");
    }
}
