package core.game.world.update.flag.context;

import core.game.node.entity.impl.Animator.Priority;

/** Adapter: an animation id. */
public final class Animation {
    private final int id;
    public Animation(int id) { this.id = id; }
    public Animation(int id, Priority priority) { this.id = id; }
    public static Animation create(int id) { return new Animation(id); }
    public int getId() { return id; }
}
