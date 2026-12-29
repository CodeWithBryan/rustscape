// Ernest the Chicken's copy of the content kit's ImpactHandler: handleImpact(source, hit, style) (recorded
// "handleImpact"), plus manualHit(source, hit, type) (ManorFountainDialogue's piranhas), recorded as "manualHit" with
// the owner's oid, the source (a player's oid, else its class's simple name), the hit and the type's name; both
// answer null (the content ignores the Impact). HitsplatType's constants only. Not a port of ImpactHandler.
package core.game.node.entity.combat;
import oracle.Rec;
public class ImpactHandler {
 public static enum HitsplatType { MISS, NORMAL, POISON, DISEASE, NORMAL_1, VENOM }
 final int oid;public ImpactHandler(int oid){this.oid=oid;}
 private static Object source(core.game.node.entity.Entity source){return source instanceof core.game.node.entity.player.Player?(Object)((core.game.node.entity.player.Player)source).oid:source==null?null:source.getClass().getSimpleName();}
 public Object handleImpact(core.game.node.entity.Entity source,int hit,CombatStyle style){
  Rec.emit("handleImpact",oid,source(source),hit,style==null?null:style.name());return null;}
 public Object manualHit(core.game.node.entity.Entity source,int hit,HitsplatType type){
  Rec.emit("manualHit",oid,source(source),hit,type==null?null:type.name());return null;}
}
