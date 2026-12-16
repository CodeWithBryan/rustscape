package core.game.node.entity.player.link;
import core.game.component.Component;
import oracle.W;
/** Adapter: the opens and closes, recorded. */
public final class InterfaceManager {
    public Component openComponent(int componentId) { return open(new Component(componentId)); }
    public Component open(Component component) { W.emit("openComponent", component.getId()); return component; }
    public boolean close() { W.emit("closeInterface"); return true; }
}
