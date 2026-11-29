package core.game.node.entity.combat;
import core.game.node.entity.Entity;
// setDisabledTicks is recorded; the hitsplat type is the constant ContentAPI impact passes.
public class ImpactHandler {
    public enum HitsplatType { NORMAL, NORMAL_1, POISON, DISEASE, DISEASE_1, VENOM, HEAL }
    private final Entity entity;
    public ImpactHandler(Entity entity) { this.entity = entity; }
    public Object manualHit(Entity source, int hit, HitsplatType type) {
        oracle.W.emit("manual_hit", oracle.W.label(entity), oracle.W.label(source), hit, type.name());
        return null;
    }
    public void setDisabledTicks(int ticks) { oracle.W.emit("disabled_ticks", oracle.W.label(entity), ticks); }
}
