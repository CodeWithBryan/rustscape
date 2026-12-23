package core.game.node.entity.player.link;
import core.game.component.Component;
import oracle.W;
/** Adapter: records open. */
public final class InterfaceManager {
    public Component open(Component component) { W.emit("openInterface", component.getId()); return component; }
}
