package core.game.world.update.flag.context;
import core.game.node.entity.impl.Animator.Priority;
/** Adapter: an animation by id (the priority is not modelled). */
public class Animation {
    private final int id;
    public Animation(int id) { this.id = id; }
    public Animation(int id, Priority priority) { this.id = id; }
    public int getId() { return id; }
}
