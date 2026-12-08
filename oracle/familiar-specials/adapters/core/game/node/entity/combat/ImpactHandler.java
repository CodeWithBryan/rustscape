package core.game.node.entity.combat;
import core.game.node.entity.Entity;
import oracle.W;
public class ImpactHandler {
    private final Entity entity;
    public ImpactHandler(Entity entity) { this.entity = entity; }
    public enum HitsplatType { NORMAL, NORMAL_1, MISS, POISON, DISEASE, DISEASE_1, VENOM, HEAL }
    public void manualHit(Entity source, int hit, HitsplatType type) { W.emit("manual_hit", entity.key, W.key(source), hit); }
    public void handleImpact(Entity source, int hit, CombatStyle style, BattleState state) {
        W.emit("handle_impact", entity.key, W.key(source), hit, style.name());
    }
}
