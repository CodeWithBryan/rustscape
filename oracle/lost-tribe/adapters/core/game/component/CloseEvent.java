package core.game.component;

/** Adapter: the close event interface. Not a port. */
public interface CloseEvent {
    boolean close(core.game.node.entity.player.Player player, Component c);
}
