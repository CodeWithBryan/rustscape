package core.game.world.update.flag.context;
import core.game.node.entity.impl.Animator.Priority;
public class Animation {
    public final int id; public final Priority priority;
    public Animation(int id) { this(id, Priority.MID); }
    public Animation(int id, Priority priority) { this.id = id; this.priority = priority; }
    public Definition getDefinition() { return new Definition(id); }
    // getDefinition().getDurationTicks(): recorded; the case's "animTicks".
    public static final class Definition {
        private final int id;
        Definition(int id) { this.id = id; }
        public int getDurationTicks() { oracle.W.emit("animation_ticks", id); return oracle.W.number("animTicks", 3); }
    }
    public static Animation create(int id) { return new Animation(id); }
}
