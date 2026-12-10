package core.game.node.entity.player.link;
import oracle.W;
/** Adapter: the ecto charges (the case's `ecto`). */
public final class GlobalData {
    public int getEctoCharges() { int v = W.state.get("ecto") == null ? 0 : W.number("ecto"); W.emit("getEctoCharges", v); return v; }
    @SuppressWarnings("unchecked")
    public void setEctoCharges(int v) { W.state.put("ecto", (long) v); W.emit("setEctoCharges", v); }
}
