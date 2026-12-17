package core.game.node.entity.combat;
import oracle.W;
/** Adapter: setDisabledTicks, recorded. */
public final class ImpactHandler {
    public void setDisabledTicks(int ticks) { W.emit("disabledTicks", ticks); }
}
