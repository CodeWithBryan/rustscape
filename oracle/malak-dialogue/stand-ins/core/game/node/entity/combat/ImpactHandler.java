// Recording stand-in for the ImpactHandler Malak cuts the player with (MalakDialogue): the content kit's
// handleImpact(source, hit, style) unchanged, plus manualHit(source, hit, type), recorded as "manualHit" with the hit
// player's oid, the source's oid, the hit and the type's name; it answers null (the original's Impact, which the
// dialogue does not read). HitsplatType's constants are the pinned source's line. Not a port of ImpactHandler.
package core.game.node.entity.combat;
import oracle.Rec;
public class ImpactHandler {
 public static enum HitsplatType {
  /* ORIGINAL_LINE core/game/node/entity/combat/ImpactHandler.java :: MISS, NORMAL, */
 }
 final int oid;public ImpactHandler(int oid){this.oid=oid;}
 public Object handleImpact(core.game.node.entity.Entity source,int hit,CombatStyle style){
  Rec.emit("handleImpact",oid,source instanceof core.game.node.entity.player.Player?(Object)((core.game.node.entity.player.Player)source).oid:source==null?null:source.getClass().getSimpleName(),hit,style==null?null:style.name());return null;}
 public Object manualHit(core.game.node.entity.Entity source,int hit,HitsplatType type){Rec.emit("manualHit",oid,source==null?null:source.oid(),hit,type==null?null:type.name());return null;}
}
