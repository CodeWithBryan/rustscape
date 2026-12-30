// The Dig Site's PacketDispatch (copied: keep the two alike) plus the five-argument sendItemZoomOnInterface.
// The Dig Site's copy of the quest kit's PacketDispatch: the dialogue-dsl stand-in's members, plus sendSceneryAnimation
// (DragonSlayer's magic door), recorded as "sceneryAnimation" with the scenery's id and the animation's, and
// sendModelOnInterface (TheDigSite's reward screen), recorded as "model".
package core.game.node.entity.player.link;
import oracle.Rec;import java.util.*;
public class PacketDispatch {
 public final int oid;public PacketDispatch(int oid){this.oid=oid;}
 public void sendString(String s,int iface,int child){Rec.emit("text",oid,Rec.units(s),iface,child);}
 public void sendInterfaceConfig(int iface,int child,boolean hidden){Rec.emit("hidden",oid,iface,child,hidden);}
 public void sendAnimationInterface(int anim,int iface,int child){Rec.emit("anim",oid,anim,iface,child);}
 public void sendItemOnInterface(int item,int amount,int iface,int child){Rec.emit("itemOn",oid,item,amount,iface,child);}
 public void sendNpcOnInterface(int npc,int iface,int child){Rec.emit("npcOn",oid,npc,iface,child);}
 public void sendPlayerOnInterface(int iface,int child){Rec.emit("playerOn",oid,iface,child);}
 public void sendRepositionOnInterface(int iface,int child,int x,int y){Rec.emit("reposition",oid,iface,child,x,y);}
 public void sendModelOnInterface(int model,int iface,int child,int zoom){Rec.emit("model",oid,model,iface,child,zoom);}
 public void sendAngleOnInterface(int iface,int child,int zoom,int pitch,int yaw){Rec.emit("angle",oid,iface,child,zoom,pitch,yaw);}
 public void sendItemZoomOnInterface(int item,int zoom,int iface,int child){Rec.emit("itemZoom",oid,item,zoom,iface,child);}
 /** The five-argument form (ShieldofArrav.finish, compiled only: the class is not registered here). */
 public void sendItemZoomOnInterface(int item,int amount,int zoom,int iface,int child){throw new UnsupportedOperationException("sendItemZoomOnInterface(item, amount, ...)");}
 public void sendRunScript(int id,String types,Object...objects){List<Object> out=new ArrayList<>();for(Object o:objects)out.add(oracle.Describe.value(o));Rec.emit("runScript",oid,id,types,out);}
 public void sendMessage(String s){Rec.emit("dmessage",oid,Rec.units(s));}
 public void sendSceneryAnimation(core.game.node.scenery.Scenery scenery,core.game.world.update.flag.context.Animation animation){Rec.emit("sceneryAnimation",oid,scenery==null?null:scenery.getId(),animation.getId());}
}
