package core.game.node.entity;

/** Adapter: an entity (its location unrecorded). Not a port. */
public class Entity extends core.game.node.Node {
    public core.game.node.entity.player.Player asPlayer() { return (core.game.node.entity.player.Player) this; }
}
