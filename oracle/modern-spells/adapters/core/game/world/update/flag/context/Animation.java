package core.game.world.update.flag.context;
import core.game.node.entity.impl.Animator.Priority;
/** Adapter: an animation's id and priority (the constructors the sources call). */
public final class Animation {
    private final int id; private final Priority priority;
    public Animation(int id) { this(id, Priority.MID); }
    public Animation(int id, Priority priority) { this.id = id; this.priority = priority; }
    public static Animation create(int id) { return new Animation(id); }
    public int getId() { return id; }
    /** getDuration(): the definition's ticks, recorded and answered by the case ("durations", 1 without one). */
    public int getDuration() {
        oracle.W.emit("animationDuration", id);
        Object d = oracle.W.object("durations").get(Integer.toString(id));
        return d == null ? 1 : ((Number) d).intValue();
    }
    public Priority getPriority() { return priority; }
}
