// Recording stand-in for ImpactHandler (PriestInPerilOptionPlugin's monuments): handleImpact(source, hit, style), recorded as
// "handleImpact" with the owner's oid, the source (a player's oid, else its class's simple name), the hit and the
// style's name; it answers null (the content ignores the Impact). Not a port of ImpactHandler.
package core.game.node.entity.combat;
import oracle.Rec;
public class ImpactHandler {
 final int oid;public ImpactHandler(int oid){this.oid=oid;}
 public Object handleImpact(core.game.node.entity.Entity source,int hit,CombatStyle style){
  Rec.emit("handleImpact",oid,source instanceof core.game.node.entity.player.Player?(Object)((core.game.node.entity.player.Player)source).oid:source==null?null:source.getClass().getSimpleName(),hit,style==null?null:style.name());return null;}
}
