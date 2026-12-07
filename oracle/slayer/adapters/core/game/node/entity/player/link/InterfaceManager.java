package core.game.node.entity.player.link;

import core.game.component.Component;
import core.game.component.ComponentPlugin;
import core.game.node.entity.player.Player;
import oracle.W;

/** Adapter: the opened component (state "opened" at the start); open runs the component's plugin. */
public final class InterfaceManager {
    private final Player player;
    public InterfaceManager(Player player) { this.player = player; }
    public Component open(Component component) {
        W.emit("openInterface", component.getId());
        W.opened = component;
        ComponentPlugin plugin = W.componentPlugins.get(component.getId());
        if (plugin != null) plugin.open(player, component);
        return component;
    }
    public Component getOpened() {
        W.emit("opened");
        return W.opened;
    }
}
