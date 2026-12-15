package core.game.node.entity.player.link;
import oracle.W;
/** Adapter: the saved flag the content reads, the case's. */
public final class GlobalData {
    public boolean hasTiedLumbridgeRope() { W.emit("hasTiedLumbridgeRope"); return Boolean.TRUE.equals(W.state.get("rope")); }
}
