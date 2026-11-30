// Replaces the dialogue-dsl Container stand-in for content ports: the same getAmount (recorded as "invAmount",
// answered from the case's "inventory" unchanged), plus the members content reaches on a player's inventory, bank
// and equipment. Each container holds its own items, filled from the case ("inventory", "bankItems", "equipment":
// id -> amount) and changed by add, so a later containsItem sees an earlier add. Nothing here is a port of
// Container: every call is recorded and answered from that state or the case.
//   containsItem(item): the stored amount of the id >= the item's amount (Container.contains(id, amount));
//   add(item): false with nothing stored once the case's "room" (successful adds; unlimited when absent) is used up;
//   freeSlots(): the case's "freeSlots" (28 when absent);
//   contains(id, amount) (the Woodsman tutor): recorded as "invContains" with the container's oid, answered from
//   the case's "inventory";
//   remove(item) (the Woodsman tutor): recorded as "invRemove" with the item's ref; true (its result is discarded).
package core.game.container;
import oracle.Rec;import core.game.node.item.Item;import java.util.*;
public class Container {
 final int oid;public final String kind;public final Map<Integer,Integer> items=new TreeMap<>();
 public Container(int oid){this(oid,"inventory");}
 @SuppressWarnings("unchecked") public Container(int oid,String kind){this.oid=oid;this.kind=kind;
  Object raw=oracle.Oracle.worldValue("bank".equals(kind)?"bankItems":kind);
  if(raw instanceof Map)for(Map.Entry<Object,Object> e:((Map<Object,Object>)raw).entrySet())items.put(Integer.parseInt(String.valueOf(e.getKey())),Rec.n(e.getValue()));}
 public int getAmount(Item item){Rec.emit("invAmount",oid,item==null?null:item.ref);return item==null?0:oracle.Oracle.inventory(item.getId());}
 public boolean containsItem(Item item){Rec.emit("containsItem",kind,item.getId(),item.getAmount());return items.getOrDefault(item.getId(),0)>=item.getAmount();}
 public boolean add(Item item){Rec.emit("add",kind,item.getId(),item.getAmount());if(!oracle.Oracle.takeRoom())return false;items.merge(item.getId(),item.getAmount(),Integer::sum);return true;}
 public int freeSlots(){Rec.emit("freeSlots",kind);Object v=oracle.Oracle.worldValue("freeSlots");return v==null?28:Rec.n(v);}
 public boolean contains(int id,int amount){Rec.emit("invContains",oid,id,amount);return oracle.Oracle.inventory(id)>=amount;}
 public boolean remove(Item item){Rec.emit("invRemove",oid,item==null?null:item.ref);return true;}
}
