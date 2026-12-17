package core.game.node.entity.npc;

import core.game.world.map.Location;
import core.plugin.Plugin;

/** Adapter: AbstractNPC's constructors (the autowalk one calls setWalks). */
public abstract class AbstractNPC extends NPC implements Plugin<Object> {
    public AbstractNPC(int id, Location location) { this(id, location, true); }
    public AbstractNPC(int id, Location location, boolean autowalk) { super(id, location); super.setWalks(autowalk); }
    public abstract AbstractNPC construct(int id, Location location, Object... objects);
    public abstract int[] getIds();
    public Plugin<Object> newInstance(Object arg) { return this; }
    public Object fireEvent(String identifier, Object... args) { return null; }
    public void sendImpact(core.game.node.entity.combat.BattleState state) { oracle.W.emit("superImpact"); }
    public void onAttack(core.game.node.entity.Entity target) { }
}
