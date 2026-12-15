package core.game.node.entity.player.link;
import core.game.component.Component;
import core.game.node.entity.player.Player;
import oracle.W;
/** Adapter: the overlay calls, recorded. */
public final class InterfaceManager {
    private final Player player;
    public InterfaceManager(Player player) { this.player = player; }
    public void openOverlay(Component component) { W.emit("openOverlay", player.index, component.getId()); }
    public void closeOverlay() { W.emit("closeOverlay", player.index); }
}
