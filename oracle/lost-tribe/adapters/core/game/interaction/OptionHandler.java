package core.game.interaction;

/** Adapter: OptionHandler's members (getDestination defaults to null). Not a port. */
public abstract class OptionHandler implements core.plugin.Plugin<Object> {
    public abstract boolean handle(core.game.node.entity.player.Player player, core.game.node.Node node, String option);
    public core.game.world.map.Location getDestination(core.game.node.Node n, core.game.node.Node node) { return null; }
    public Object fireEvent(String identifier, Object... args) { return null; }
}
