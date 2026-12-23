package core.game.node.entity.impl;
import core.game.node.entity.combat.CombatPulse;
import core.game.world.map.Location;
import oracle.W;
/** Adapter: the combat pulse and the teleport location (recorded). */
public final class Properties {
    private final CombatPulse combat = new CombatPulse();
    public CombatPulse getCombatPulse() { return combat; }
    public void setTeleportLocation(Location location) { W.emit("setTeleportLocation", W.tile(location)); }
}
