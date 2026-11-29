// Replaces the dialogue-dsl Container stand-in (oracle/dialogue-dsl/Standins.java): its getAmount, unchanged, plus
// the members the Woodsman tutor calls on the inventory: freeSlots(), contains(id, amount), remove(Item) and
// add(Item). Each records its call; the answers come from the case's world (`freeSlots`, default 28; `inventory`
// amounts for contains). remove and add answer true: the tutor discards their results.
package core.game.container;
import oracle.Rec;import core.game.node.item.Item;
public class Container {
 final int oid;public Container(int oid){this.oid=oid;}
 public int getAmount(Item item){Rec.emit("invAmount",oid,item==null?null:item.ref);return item==null?0:oracle.Oracle.inventory(item.getId());}
 public int freeSlots(){Rec.emit("invFreeSlots",oid);return oracle.Oracle.worldInt("freeSlots",28);}
 public boolean contains(int id,int amount){Rec.emit("invContains",oid,id,amount);return oracle.Oracle.inventory(id)>=amount;}
 public boolean remove(Item item){Rec.emit("invRemove",oid,item==null?null:item.ref);return true;}
 public boolean add(Item item){Rec.emit("invAdd",oid,item==null?null:item.ref);return true;}
}
