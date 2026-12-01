// Replaces the dialogue-dsl Container stand-in for content ports: the same getAmount(Item) (recorded as
// "invAmount", answered from the case's "inventory" unchanged), plus the members content reaches on a player's
// inventory, banks and equipment, each recorded with the container's kind and answered from that container's own
// items. Each container holds its items from the case ("inventory", "bankItems" (the primary bank),
// "bankSecondary", "equipment": id -> amount), changed by every add and remove. Its size is the original
// container's (inventory 28, equipment 14, a bank 496); an item takes one slot per stack, or one slot per unit when
// the case lists its id in "unstackable". Nothing here is a port of Container: every call is recorded and answered from
// that state or the case (the recording host, oracle/content-kit/hosts.rs, answers alike).
//   containsItem(item) / contains(id, amount): the stored amount of the id >= the amount;
//   add(item): with the case's "room" (successful adds; absent: no limit but the size) used up, or no room for
//   the item, false with nothing stored; otherwise stored;
//   remove(item): false unless the container holds the amount; otherwise taken;
//   freeSlots(): the case's "freeSlots" when given, otherwise the size less the slots the items take;
//   hasSpaceFor(item): the item's slots <= freeSlots;  getAmount(id): the stored amount;
//   get(slot): the equipment's case "worn" (slot -> [id, amount]) as a new Item, null for an empty slot.
package core.game.container;
import oracle.Rec;import core.game.node.item.Item;import java.util.*;
public class Container {
 final int oid;public final String kind;public final Map<Integer,Integer> items=new TreeMap<>();
 public Container(int oid){this(oid,"inventory");}
 @SuppressWarnings("unchecked") public Container(int oid,String kind){this.oid=oid;this.kind=kind;
  Object raw=oracle.Oracle.worldValue("bank".equals(kind)?"bankItems":kind);
  if(raw instanceof Map)for(Map.Entry<Object,Object> e:((Map<Object,Object>)raw).entrySet())items.put(Integer.parseInt(String.valueOf(e.getKey())),Rec.n(e.getValue()));}
 /** The original container's size. */
 public int capacity(){switch(kind){case "inventory":return 28;case "equipment":return 14;default:return 496;}}
 public static boolean stackable(int id){Object s=oracle.Oracle.worldValue("unstackable");return !(s instanceof List&&((List<?>)s).stream().anyMatch(v->Rec.n(v)==id));}
 /** The slots an add of the item would take. */
 public int need(int id,int amount){if(stackable(id))return items.getOrDefault(id,0)==0?1:0;return Math.max(amount,0);}
 /** freeSlots() without the recording. */
 public int free(){Object v=oracle.Oracle.worldValue("freeSlots");if(v!=null)return Rec.n(v);
  int used=0;for(Map.Entry<Integer,Integer> e:items.entrySet())used+=stackable(e.getKey())?1:e.getValue();return capacity()-used;}
 /** add(item) without the recording. */
 public boolean store(int id,int amount){if(oracle.Oracle.worldValue("room")!=null){if(!oracle.Oracle.takeRoom())return false;}
  else if(need(id,amount)>free())return false;
  items.merge(id,amount,Integer::sum);return true;}
 /** remove(item) without the recording. */
 public boolean take(int id,int amount){int held=items.getOrDefault(id,0);if(held<amount)return false;
  if(held==amount)items.remove(id);else items.put(id,held-amount);return true;}
 public int held(int id){return items.getOrDefault(id,0);}
 public int getAmount(Item item){Rec.emit("invAmount",oid,item==null?null:item.ref);return item==null?0:oracle.Oracle.inventory(item.getId());}
 public int getAmount(int id){Rec.emit("getAmount",kind,id);return held(id);}
 public boolean containsItem(Item item){Rec.emit("containsItem",kind,item.getId(),item.getAmount());return held(item.getId())>=item.getAmount();}
 public boolean contains(int id,int amount){Rec.emit("contains",kind,id,amount);return held(id)>=amount;}
 public boolean add(Item item){Rec.emit("add",kind,item.getId(),item.getAmount());return store(item.getId(),item.getAmount());}
 public boolean remove(Item item){Rec.emit("remove",kind,item.getId(),item.getAmount());return take(item.getId(),item.getAmount());}
 public int freeSlots(){Rec.emit("freeSlots",kind);return free();}
 public boolean hasSpaceFor(Item item){Rec.emit("hasSpaceFor",kind,item.getId(),item.getAmount());return need(item.getId(),item.getAmount())<=free();}
 public Item get(int slot){Rec.emit("get",kind,slot);if(!"equipment".equals(kind))throw new IllegalStateException("the case gives get(slot) only for the equipment");
  Object worn=oracle.Oracle.mapValue("worn",String.valueOf(slot));if(!(worn instanceof List))return null;List<?> w=(List<?>)worn;return new Item(Rec.n(w.get(0)),Rec.n(w.get(1)));}
}
