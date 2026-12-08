package core.game.node.entity.combat;
import core.game.node.entity.Entity;
import oracle.W;
public class BattleState {
    public BattleState(Entity entity, Entity victim) { W.emit("battle_state", W.key(entity), W.key(victim)); }
    public void setEstimatedHit(int hit) { W.emit("set_estimated_hit", hit); }
}
