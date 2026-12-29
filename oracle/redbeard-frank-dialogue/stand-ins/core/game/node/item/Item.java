// Redbeard Frank's corpus's copy of the content kit's Item (keep the two alike), a Node as the original's is
// (PiratesTreasurePlugin's handle casts its node to Item).
// Replaces the dialogue-dsl Item stand-in for content ports: the same members and recording, except that an Item
// built by a class initialiser (a content constant such as HarlanDialogue.SWORD) is not recorded.
package core.game.node.item;
import oracle.Rec;
public class Item extends core.game.node.Node {
 public static java.util.List<Item> all=new java.util.ArrayList<>();
 public final int ref;public int rawId,rawAmount;public String rawName;
 public Item(int id){this(id,1);}
 public Item(int id,int amount){rawId=id;rawAmount=amount;rawName="Item "+id;
  // A static constant: the JVM builds it once, at the class's initialisation, before whichever case first touches the
  // class. It is a constant of the content, neither listed nor recorded (ref -1), so no case depends on case order.
  boolean constant=false;for(StackTraceElement e:Thread.currentThread().getStackTrace())constant|="<clinit>".equals(e.getMethodName())&&!e.getClassName().startsWith("oracle.");
  if(constant){ref=-1;return;}
  ref=all.size();all.add(this);Rec.emit("newItem",ref,id,amount);}
 public int getId(){return rawId;}public int getAmount(){return rawAmount;}
 public String getName(){Rec.emit("itemName",ref);return rawName;}
}
