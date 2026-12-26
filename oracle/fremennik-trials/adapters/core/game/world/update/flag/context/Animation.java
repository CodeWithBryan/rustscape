package core.game.world.update.flag.context;

import core.game.node.entity.impl.Animator.Priority;

/** Adapter: an animation id and priority (MID by default, as the original's). Not a port. */
public class Animation {
    private final int id;
    private final Priority priority;
    public Animation(int id) { this(id, Priority.MID); }
    public Animation(int id, Priority priority) { this.id = id; this.priority = priority; }
    public int getId() { return id; }
    public String priorityName() { return priority.name(); }
}
