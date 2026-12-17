package core.game.node.entity.player.link;
import oracle.W;
/** Adapter: open and close recorded. */
public final class InterfaceManager {
    public boolean close() { W.emit("close"); return true; }
    public boolean close(core.game.component.Component component) { W.emit("closeInterface", component.getId()); return true; }
    public core.game.component.Component open(core.game.component.Component component) { W.emit("openInterface", component.getId()); return component; }
}
