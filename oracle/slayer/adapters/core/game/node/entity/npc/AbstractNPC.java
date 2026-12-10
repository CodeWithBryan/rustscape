package core.game.node.entity.npc;
import core.game.node.entity.Entity;
import core.game.node.entity.combat.BattleState;
import core.game.node.entity.combat.CombatSwingHandler;
import core.game.world.map.Location;
import core.plugin.Plugin;
import oracle.W;
/** Adapter: the super members the slayer classes call, recorded. */
public abstract class AbstractNPC extends NPC implements Plugin<Object> {
    public AbstractNPC(int id, Location location) { super(id, location); }
    public AbstractNPC(int id, Location location, boolean autowalk) { super(id, location); }
    public abstract AbstractNPC construct(int id, Location location, Object... objects);
    public abstract int[] getIds();
    public void checkImpact(BattleState state) { W.emit("super.checkImpact"); }
    public void onImpact(Entity entity, BattleState state) { W.emit("super.onImpact"); }
    public CombatSwingHandler getSwingHandler(boolean swing) { return null; }
    @Override public Plugin<Object> newInstance(Object arg) throws Throwable { W.emit("super.newInstance"); return this; }
    @Override public Object fireEvent(String identifier, Object... args) { return null; }
}
