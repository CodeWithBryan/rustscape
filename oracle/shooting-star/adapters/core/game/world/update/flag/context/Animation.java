package core.game.world.update.flag.context;
/** Adapter: the id. */
public final class Animation {
    private final int id;
    public Animation(int id) { this.id = id; }
    public Animation(int id, core.game.node.entity.impl.Animator.Priority priority) { this.id = id; }
    public int getId() { return id; }
}
