package core.game.node.entity.combat.equipment;
import core.game.node.Node;
import core.game.world.update.flag.context.Animation;
/** Adapter (compile-only): the breath Elvarg's handler names. */
public enum FireType {
    FIERY_BREATH;
    public Animation getAnimation() { throw new IllegalStateException("not modelled"); }
    public Task getTask() { throw new IllegalStateException("not modelled"); }
    public static final class Task { public boolean exec(Node node, Node... n) { throw new IllegalStateException("not modelled"); } }
}
