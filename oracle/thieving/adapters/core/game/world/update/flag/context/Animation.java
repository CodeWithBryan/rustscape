package core.game.world.update.flag.context;
import core.game.node.entity.impl.Animator.Priority;
/** Adapter: the id and the priority (MID when none is given, as in the original). */
public class Animation {
    private final int id; private final Priority priority;
    public Animation(int id) { this(id, Priority.MID); }
    public Animation(int id, Priority priority) { this.id = id; this.priority = priority; }
    public int getId() { return id; }
    public Priority getPriority() { return priority; }
    /** Adapter: records the query; the declared duration (the cache's animation definition is not covered). */
    public int getDuration() { oracle.W.emit("duration", id); return oracle.W.number("duration"); }
}
