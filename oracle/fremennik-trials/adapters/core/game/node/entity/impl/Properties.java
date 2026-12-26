package core.game.node.entity.impl;

import core.game.world.map.Location;
import oracle.W;

/** Adapter: an entity's teleport location (recorded) and combat pulse. Not a port. */
public class Properties {
    private final core.game.node.entity.Entity owner;
    private final core.game.node.entity.combat.CombatPulse combatPulse;
    public Properties(core.game.node.entity.Entity owner) {
        this.owner = owner;
        this.combatPulse = new core.game.node.entity.combat.CombatPulse(owner);
    }
    public void setTeleportLocation(Location l) { W.emit("teleportLocation", W.name(owner), W.loc(l)); }
    public Location getTeleportLocation() { throw new IllegalStateException("Properties.getTeleportLocation is not modelled"); }
    public core.game.node.entity.combat.CombatPulse getCombatPulse() { return combatPulse; }
}
