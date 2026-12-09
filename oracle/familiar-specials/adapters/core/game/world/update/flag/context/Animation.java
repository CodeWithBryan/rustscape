package core.game.world.update.flag.context;
import core.game.node.entity.impl.Animator.Priority;
public class Animation {
    public final int id; public final Priority priority;
    public Animation(int id) { this(id, Priority.MID); }
    public Animation(int id, Priority priority) { this.id = id; this.priority = priority; }
    public Definition getDefinition() { throw new UnsupportedOperationException(); }
    public static final class Definition { public int getDurationTicks() { throw new UnsupportedOperationException(); } }
    public static Animation create(int id) { return new Animation(id); }
}
