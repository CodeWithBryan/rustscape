package core.game.system.timer;
import core.game.node.entity.Entity;
/** Adapter: a timer's interval and identifier; run is the class's. */
public abstract class RSTimer {
    public final int runInterval; public final String identifier;
    public RSTimer(int runInterval, String identifier) { this.runInterval = runInterval; this.identifier = identifier; }
    public abstract boolean run(Entity entity);
}
