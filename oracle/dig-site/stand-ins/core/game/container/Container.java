// The quest kit's Container: the content kit's (oracle/content-kit/stand-ins, unchanged below) plus
// containItems(ids...) (the original body: contains(id, 1) of each until one is missing), containsAtLeastOneItem(ids)
// (the original text: getAmount(id) of each until one is held), isFull() (the original text: freeSlots() < 1), remove(item, fire)
// (recorded "removeFire" with the kind, id, amount and the flag, as Mathias's overlay records it), remove(items...)
// (the original body: remove(item, false) of each, then update(), recorded "update" with the kind), and two more it
// models: add(item, player) (the recorded add, then, when it fails,
// GroundItemManager.create(item, player), recorded "groundCreatePlayer") and add(items...) (the recorded add of
// each non-null item in turn, stopping at the first that fails), isEmpty() and itemCount() (recorded "isEmpty" and
// "itemCount" with the kind, answered from the slots the items take) and BankContainer's openDepositBox() (recorded
// "openDepositBox" with the kind; a bank here is this class). The content kit's text follows.
// Replaces the dialogue-dsl Container stand-in for content ports: the members content reaches on a player's
// inventory, banks and equipment, each recorded with the container's kind and answered from that container's own
// items (getAmount(Item) keeps the old "invAmount" record, with the player's oid and the item's ref). Each container
// holds its items from the case ("inventory", "bankItems" (the primary bank), "bankSecondary", "equipment":
// id -> amount), changed by every add and remove. Its size is the original container's (inventory 28, equipment 14,
// a bank 496). A bank always stacks (Container.ALWAYS_STACK); in the inventory and the equipment an item takes one
// slot per stack when the case lists its id in "stackable" and one slot per unit when it lists it in "unstackable"
// (the original reads the item definition, which the kit does not have): a size check of an item the case lists in
// neither fails. Nothing here is a port of Container: every call is recorded and answered from that state or the
// case (the recording host, oracle/content-kit/hosts.rs, answers alike).
//   containsItem(item) / contains(id, amount): the stored amount of the id >= the amount;
//   add(item): with the case's "room" (successful adds) given, one of those, without a size check; otherwise false
//   with nothing stored when the item does not fit; otherwise stored;
//   remove(item): false when the container holds none of the id (the original's slot -1) or less than the amount;
//   otherwise taken;
//   freeSlots(): the case's "freeSlots" when given, otherwise the size less the slots the items take;
//   hasSpaceFor(item): the item's slots <= freeSlots;  getAmount(id), getAmount(item): the stored amount;
//   get(slot): the equipment's case "worn" (slot -> [id, amount]) as a new Item, null for an empty slot.
// The Dig Site's overlay adds getSlot(item) (recorded "getSlot" with the kind and the id; ArchaeologicalExpertListener's
// replaceAll): a model, not the original's slot array: each held id is one slot, numbered in ascending id order (-1 for
// an id not held); slotId(slot) is the id at that slot, for ContentAPI.replaceSlot's model.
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
 boolean bank(){return kind.startsWith("bank");}
 static boolean listed(String key,int id){Object s=oracle.Oracle.worldValue(key);return s instanceof List&&((List<?>)s).stream().anyMatch(v->Rec.n(v)==id);}
 /** Whether the item stacks, as the case lists it: "stackable" or "unstackable" (neither fails). */
 public static boolean stackable(int id){if(listed("stackable",id))return true;if(listed("unstackable",id))return false;
  throw new IllegalStateException("the case gives no stackability for item "+id);}
 /** The slots an add of the item would take. */
 public int need(int id,int amount){if(bank()||stackable(id))return items.getOrDefault(id,0)==0?1:0;return Math.max(amount,0);}
 /** freeSlots() without the recording. */
 public int free(){Object v=oracle.Oracle.worldValue("freeSlots");if(v!=null)return Rec.n(v);
  int used=0;for(Map.Entry<Integer,Integer> e:items.entrySet())used+=bank()||stackable(e.getKey())?1:e.getValue();return capacity()-used;}
 /** add(item) without the recording. */
 public boolean store(int id,int amount){if(oracle.Oracle.worldValue("room")!=null){if(!oracle.Oracle.takeRoom())return false;}
  else if(need(id,amount)>free())return false;
  items.merge(id,amount,Integer::sum);return true;}
 /** remove(item) without the recording. */
 public boolean take(int id,int amount){int held=items.getOrDefault(id,0);if(held==0||held<amount)return false;
  if(held==amount)items.remove(id);else items.put(id,held-amount);return true;}
 public int held(int id){return items.getOrDefault(id,0);}
 public int getSlot(Item item){Rec.emit("getSlot",kind,item==null?null:item.getId());if(item==null)return -1;int i=0;for(int id:items.keySet()){if(id==item.getId())return i;i++;}return -1;}
 public Integer slotId(int slot){int i=0;for(int id:items.keySet()){if(i==slot)return id;i++;}return null;}
 public int getAmount(Item item){Rec.emit("invAmount",oid,item==null?null:item.ref);return item==null?0:held(item.getId());}
 public int getAmount(int id){Rec.emit("getAmount",kind,id);return held(id);}
 public boolean containsItem(Item item){Rec.emit("containsItem",kind,item.getId(),item.getAmount());return held(item.getId())>=item.getAmount();}
 public boolean contains(int id,int amount){Rec.emit("contains",kind,id,amount);return held(id)>=amount;}
 public boolean add(Item item){Rec.emit("add",kind,item.getId(),item.getAmount());return store(item.getId(),item.getAmount());}
 public boolean add(Item item,core.game.node.entity.player.Player player){if(!add(item)){core.game.node.item.GroundItemManager.create(item,player);return false;}return true;}
 public boolean add(Item... items){boolean all=true;for(Item item:items){if(item==null)continue;if(!add(item)){all=false;break;}}return all;}
 public boolean remove(Item item){Rec.emit("remove",kind,item.getId(),item.getAmount());return take(item.getId(),item.getAmount());}
 public int freeSlots(){Rec.emit("freeSlots",kind);return free();}
 public boolean hasSpaceFor(Item item){Rec.emit("hasSpaceFor",kind,item.getId(),item.getAmount());return need(item.getId(),item.getAmount())<=free();}
 public Item get(int slot){Rec.emit("get",kind,slot);if(!"equipment".equals(kind))throw new IllegalStateException("the case gives get(slot) only for the equipment");
  Object worn=oracle.Oracle.mapValue("worn",String.valueOf(slot));if(!(worn instanceof List))return null;List<?> w=(List<?>)worn;return new Item(Rec.n(w.get(0)),Rec.n(w.get(1)));}
 /* ORIGINAL_METHOD core/game/container/Container.java :: public boolean containsAtLeastOneItem(int[] itemIds) { */
 /* ORIGINAL_METHOD core/game/container/Container.java :: public boolean isFull() { */
 public boolean containItems(int... itemIds){for(int i=0;i<itemIds.length;i++){if(!contains(itemIds[i],1)){return false;}}return true;}
 public boolean remove(Item item,boolean fire){Rec.emit("removeFire",kind,item.getId(),item.getAmount(),fire);return take(item.getId(),item.getAmount());}
 public boolean remove(Item... items){boolean removedAll=true;for(Item item:items){if(!remove(item,false)){removedAll=false;}}update();return removedAll;}
 public void update(){Rec.emit("update",kind);}
 public boolean isEmpty(){Rec.emit("isEmpty",kind);return free()==capacity();}
 public int itemCount(){Rec.emit("itemCount",kind);return capacity()-free();}
 public void openDepositBox(){Rec.emit("openDepositBox",kind);}
}
