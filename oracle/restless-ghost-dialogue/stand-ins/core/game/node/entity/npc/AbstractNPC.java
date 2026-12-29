// The Restless Ghost's AbstractNPC: the content kit's (a Plugin as the original: its constructor, construct, getIds,
// newInstance (itself)) plus the (id, location, autowalk) constructor RestlessGhostPlugin's GHOST is made with (the
// NPC joins the scenario's list, recorded "abstractNpc") and init, NPC's (recorded "npcInit").
package core.game.node.entity.npc;
import core.game.world.map.Location;
public abstract class AbstractNPC extends NPC implements core.plugin.Plugin<Object> {
 public AbstractNPC(int id,Location location){super(-1,id);}
 protected AbstractNPC(int id,Location location,boolean autowalk){super(id,location,true);}
 public abstract AbstractNPC construct(int id,Location location,Object... objects);
 public abstract int[] getIds();
 public core.plugin.Plugin<Object> newInstance(Object arg){return this;}
 public Object fireEvent(String identifier,Object... args){return null;}
 @Override public void init(){super.init();}
}
