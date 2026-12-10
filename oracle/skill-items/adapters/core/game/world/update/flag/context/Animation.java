package core.game.world.update.flag.context;
import core.game.node.entity.impl.Animator.Priority;
/** Adapter: an id, the priority given, if any, and the case's declared duration (`durations`, 1 without one). */
public class Animation {
    private final int id;
    private final Priority priority;
    public Animation(int id) { this(id, null); }
    public Animation(int id, Priority priority) { this.id = id; this.priority = priority; }
    /** The original's create(id) gives Priority.MID; this adapter records no priority for it. */
    public static Animation create(int id) { return new Animation(id); }
    public int getId() { return id; }
    public Priority getPriority() { return priority; }
    public int getDuration() { return oracle.W.duration(id); }
}
