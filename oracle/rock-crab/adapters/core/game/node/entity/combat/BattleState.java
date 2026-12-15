package core.game.node.entity.combat;

/** Adapter: the estimated hit alone. */
public final class BattleState {
    private int estimatedHit;
    public BattleState(int hit) { estimatedHit = hit; }
    public int getEstimatedHit() { return estimatedHit; }
    public void setEstimatedHit(int hit) { estimatedHit = hit; }
}
