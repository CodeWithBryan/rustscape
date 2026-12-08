package core.game.node.entity.combat;
import core.game.node.entity.Entity;
import oracle.W;
// getProperties().getCombatPulse().setNextAttack(ticks).
public class Properties {
    private final Entity entity;
    public Properties(Entity entity) { this.entity = entity; }
    public void setTeleportLocation(core.game.world.map.Location l) { W.emit("set_teleport_location", entity.key, l.getX(), l.getY(), l.getZ()); }
    public Pulse getCombatPulse() { return new Pulse(); }
    public final class Pulse {
        public void setNextAttack(int ticks) { W.emit("next_attack", entity.key, ticks); }
    }
}
