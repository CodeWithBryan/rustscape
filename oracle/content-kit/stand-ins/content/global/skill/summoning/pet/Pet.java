// The content kit's Pet: getItemId() recorded "petItemId" and answered from the item the manager made it with
// (FamiliarManager, the case's "petItem").
package content.global.skill.summoning.pet;
import oracle.Rec;
public final class Pet extends content.global.skill.summoning.familiar.Familiar {
 final int itemId;public Pet(int oid,int itemId){super(oid);this.itemId=itemId;}
 public int getItemId(){Rec.emit("petItemId",oid);return itemId;}
}
