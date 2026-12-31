// Ernest the Chicken's AbstractNPC: The Restless Ghost's (the content kit's, a Plugin as the original: its constructor,
// construct, getIds, newInstance (itself), plus the (id, location, autowalk) constructor of an NPC content makes (the
// NPC joins the scenario's list, recorded "abstractNpc") and init, NPC's (recorded "npcInit")), except that the
// (id, location, autowalk) constructor with a null location is a class prototype (ErnestNPC's and ErnestChickenNPC's
// `super(0, null, false)`, made by ErnestTheChicken.newInstance for definePlugins), as the two-argument one: unrecorded.
package core.game.node.entity.npc;
import core.game.world.map.Location;
public abstract class AbstractNPC extends NPC implements core.plugin.Plugin<Object> {
 public AbstractNPC(int id,Location location){super(-1,id);}
 protected AbstractNPC(int id,Location location,boolean autowalk){super(id,location,location!=null);}
 public abstract AbstractNPC construct(int id,Location location,Object... objects);
 public abstract int[] getIds();
 public core.plugin.Plugin<Object> newInstance(Object arg){return this;}
 public Object fireEvent(String identifier,Object... args){return null;}
 @Override public void init(){super.init();}
}
