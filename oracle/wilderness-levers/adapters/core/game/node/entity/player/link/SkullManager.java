package core.game.node.entity.player.link;
import oracle.W;
/** Adapter: the deep wilderness flag of the case (`deep`). */
public final class SkullManager {
    public boolean isDeepWilderness() { W.emit("isDeepWilderness"); return W.flag("deep"); }
    public void setDeepWilderness(boolean deep) { W.emit("setDeepWilderness", deep); W.state.put("deep", deep); }
}
