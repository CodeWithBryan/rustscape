package core.game.node.entity.impl;
import core.game.node.entity.combat.CombatPulse;
import core.game.world.map.Location;
import oracle.W;
/** Adapter: the declared combat level, the combat pulse and the spawn location. */
public final class Properties {
    private final CombatPulse combatPulse = new CombatPulse();
    public int getCurrentCombatLevel() { W.emit("combatLevel"); return W.number("combat"); }
    public CombatPulse getCombatPulse() { return combatPulse; }
    public Location getSpawnLocation() { W.emit("spawnLocation"); return new Location(0, 0, 0); }
}
