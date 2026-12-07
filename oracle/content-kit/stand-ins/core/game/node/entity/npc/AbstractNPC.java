// Compile-only stand-in for AbstractNPC (WizardTowerPlugin's wizard NPC), a Plugin as the original: its constructor,
// construct, getIds, newInstance (itself) and init;
// init and getProperties are not modelled and fail if a case reaches them.
package core.game.node.entity.npc;
import core.game.world.map.Location;
public abstract class AbstractNPC extends NPC implements core.plugin.Plugin<Object> {
 public AbstractNPC(int id,Location location){super(-1,id);}
 public abstract AbstractNPC construct(int id,Location location,Object... objects);
 public abstract int[] getIds();
 public core.plugin.Plugin<Object> newInstance(Object arg){return this;}
 public Object fireEvent(String identifier,Object... args){return null;}
 public void init(){throw new IllegalStateException("AbstractNPC.init is not modelled by the kit");}
 public core.game.node.entity.impl.Properties getProperties(){throw new IllegalStateException("AbstractNPC.getProperties is not modelled by the kit");}
}
