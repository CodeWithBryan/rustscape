// Stand-in for NodeUsageEvent (RestlessGhostSkull): the player, the used node and the node it is used with, read
// unrecorded (the original's getters are plain fields). The used node is held as an Object: the kit's Item is not a
// Node in every build.
package core.game.interaction;
import core.game.node.Node;import core.game.node.entity.player.Player;import core.game.node.item.Item;
public final class NodeUsageEvent {
 private final Player player;private final int componentId;private final Object used;private final Node with;
 public NodeUsageEvent(Player player,int componentId,Object used,Node with){this.player=player;this.componentId=componentId;this.used=used;this.with=with;}
 public Player getPlayer(){return player;}
 public int getComponentId(){return componentId;}
 public Object getUsed(){return used;}
 public Node getUsedWith(){return with;}
 public Item getUsedItem(){return used instanceof Item?(Item)used:null;}
 public Item getBaseItem(){Object w=with;return w instanceof Item?(Item)w:null;}
}
