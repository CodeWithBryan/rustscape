package core.game.node.entity.player.link;

import oracle.W;

/** Adapter: InterfaceManager.close, recorded. Not a port. */
public class InterfaceManager {
    public boolean close() { W.emit("closeInterface"); return true; }
}
