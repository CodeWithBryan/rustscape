package core.game.node.entity;

import core.game.node.Node;

/** Adapter: Entity.attack(node) is recorded. */
public abstract class Entity extends Node {
    public void attack(Node node) {
        oracle.W.emit("attack", tag, ((Node) node).tag);
    }
}
