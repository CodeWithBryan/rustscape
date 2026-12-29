// The quest kit's OptionHandler: the dialogue-dsl stand-in plus getDestination(node, n), which answers null as the
// original's base body does (WizardTowerPlugin overrides it); this corpus's copy adds isWalk(player, node), whose
// base body answers true (PortSarimPlugin overrides it; no case asks it).
package core.game.interaction;
import core.game.node.Node;import core.game.node.entity.player.Player;
public abstract class OptionHandler implements core.plugin.Plugin<Object> {
 public abstract boolean handle(Player player,Node node,String option);
 public boolean isWalk(){return true;}
 public boolean isWalk(Player player,Node node){return true;}
 public Object fireEvent(String identifier,Object...args){return null;}
 public core.game.world.map.Location getDestination(Node n,Node node){return null;}
}
