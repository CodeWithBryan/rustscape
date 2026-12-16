package core.game.node.entity;
import core.game.node.Node;
import core.game.world.update.flag.context.Animation;
/** Adapter. */
public abstract class Entity extends Node {
    public abstract boolean animate(Animation animation);
}
