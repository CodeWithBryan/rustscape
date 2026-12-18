package core.game.node.entity;

import core.game.node.Node;
import core.game.node.entity.impl.Animator;
import core.game.world.map.Location;

/** Adapter: an entity labelled for the trace, with its animator. */
public class Entity extends Node {
    public final String name;

    public Entity(String name, int id, Location location) {
        super(id, location);
        this.name = name;
    }

    public Animator getAnimator() {
        return new Animator(name);
    }
}
