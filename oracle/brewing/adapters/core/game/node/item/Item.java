// Shell of Item: id, amount, slot and the name the case declares ("names", "null" when absent).
package core.game.node.item;
public class Item extends core.game.node.Node {
 private final int id,amount;private int slot;
 public Item(int id){this(id,1);}
 public Item(int id,int amount){this.id=id;this.amount=amount;}
 public int getId(){return id;}public int getAmount(){return amount;}
 public int getSlot(){return slot;}public void setSlot(int s){slot=s;}
 public String getName(){return oracle.W.name(id);}
}
