package core.game.node.entity.npc;

import core.game.world.map.Location;
import core.plugin.Plugin;
import oracle.W;

/** Adapter: newInstance records the ids the class is mapped under (AbstractNPC's mapping). */
public abstract class AbstractNPC extends NPC implements Plugin<Object> {
    protected AbstractNPC(int id, Location location) { super(id, location); }
    public abstract AbstractNPC construct(int id, Location location, Object... objects);
    public abstract int[] getIds();
    public Plugin<Object> newInstance(Object arg) {
        for (int id : getIds()) W.emit("npcClass", getClass().getSimpleName(), id);
        return this;
    }
    public Object fireEvent(String identifier, Object... args) { return null; }
    public core.game.node.entity.combat.CombatSwingHandler getSwingHandler(boolean swing) { return null; }
    public boolean isAttackable(core.game.node.entity.Entity entity, core.game.node.entity.combat.CombatStyle style, boolean message) { return true; }
    public boolean canSelectTarget(core.game.node.entity.Entity target) { return true; }
}
