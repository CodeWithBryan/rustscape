package core.game.node.entity.impl;
import core.game.node.entity.combat.CombatPulse;
import core.game.node.entity.npc.NPC;
import core.game.world.map.Location;
/** Adapter: the combat pulse and the spawn location (the construction location). */
public final class Properties {
    private final CombatPulse combat;
    private final Location spawn;
    public Properties(NPC npc, Location spawn) { this.combat = new CombatPulse(npc); this.spawn = spawn; }
    /** A player's properties: only the teleport location is used. */
    public Properties() { this.combat = null; this.spawn = null; }
    public void setTeleportLocation(Location location) { oracle.W.emit("teleport", oracle.W.tile(location)); }
    public Location getTeleportLocation() { return null; }
    public CombatPulse getCombatPulse() { return combat; }
    public Location getSpawnLocation() { return spawn; }
}
