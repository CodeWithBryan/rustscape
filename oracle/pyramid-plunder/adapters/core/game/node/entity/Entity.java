package core.game.node.entity;
import core.game.node.Node;
import core.game.node.entity.impl.PulseManager;
/** Adapter: an entity of the recording world, with its pulse manager. */
public abstract class Entity extends Node {
    public PulseManager getPulseManager() { throw new UnsupportedOperationException("pulse manager"); }
}
