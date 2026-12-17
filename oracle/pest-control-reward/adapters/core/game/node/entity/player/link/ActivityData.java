package core.game.node.entity.player.link;

/** Adapter: the pest points, kept by the recording world. */
public final class ActivityData {
    public int getPestPoints() { return oracle.W.points(); }
    public void decreasePestPoints(int pestPoints) { oracle.W.decrease(pestPoints); }
}
