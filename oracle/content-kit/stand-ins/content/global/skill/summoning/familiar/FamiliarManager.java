// The content kit's FamiliarManager (GertrudeDialogue): hasFamiliar() and hasPet() recorded ("hasFamiliar",
// "hasPet" with the player's oid) and answered from the case's "familiar" ("none", "familiar" or "pet": no familiar,
// a familiar that is not a pet, a pet; default "none"); getFamiliar() recorded "getFamiliar" and answered with a
// Pet of the case's "petItem" for a pet, a plain Familiar for another, null for none; summon(item, pet, deleteItem)
// recorded "summon" with the item's id and both flags (nothing is summoned). The native side answers each with the
// port's own Host member.
package content.global.skill.summoning.familiar;
import oracle.Rec;
public class FamiliarManager {
 final int oid;public FamiliarManager(int oid){this.oid=oid;}
 static String kind(){Object v=oracle.Oracle.worldValue("familiar");return v==null?"none":String.valueOf(v);}
 public boolean hasFamiliar(){Rec.emit("hasFamiliar",oid);return !kind().equals("none");}
 public boolean hasPet(){Rec.emit("hasPet",oid);return kind().equals("pet");}
 public Familiar getFamiliar(){Rec.emit("getFamiliar",oid);switch(kind()){
  case "pet":{Object v=oracle.Oracle.worldValue("petItem");return new content.global.skill.summoning.pet.Pet(oid,v==null?0:Rec.n(v));}
  case "familiar":return new Familiar(oid);default:return null;}}
 public void summon(core.game.node.item.Item item,boolean pet,boolean deleteItem){Rec.emit("summon",oid,item.getId(),pet,deleteItem);}
}
