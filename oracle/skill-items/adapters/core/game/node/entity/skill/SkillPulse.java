package core.game.node.entity.skill;

import core.game.node.Node;
import core.game.node.entity.impl.Animator.Priority;
import core.game.node.entity.player.Player;
import core.game.system.task.Pulse;
import core.game.world.update.flag.context.Animation;

/**
 * Adapter: the pinned constructor, start, pulse and stop spliced verbatim;
 * the tool and resource fields (gathering types) are left out.
 */
public abstract class SkillPulse<T extends Node> extends Pulse {
    protected final Player player;
    protected T node;
    protected boolean resetAnimation = true;

    /* CONSTRUCTOR */

    @Override
    /* START */

    @Override
    /* PULSE */

    @Override
    /* STOP */

    public abstract boolean checkRequirements();

    public abstract void animate();

    public abstract boolean reward();

    public void message(int type) {
    }
}
