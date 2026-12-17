package core.game.node.entity.combat;

/** Adapter: the estimated and secondary hits the case declares. */
public final class BattleState {
    private int estimated, secondary;
    public BattleState(int estimated, int secondary) { this.estimated = estimated; this.secondary = secondary; }
    public int getEstimatedHit() { return estimated; }
    public int getSecondaryHit() { return secondary; }
    public void setEstimatedHit(int hit) { estimated = hit; }
    public void setSecondaryHit(int hit) { secondary = hit; }
}
