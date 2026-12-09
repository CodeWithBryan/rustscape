// Stand-in for the ImplingNode member content reads: getReward(), the impling's jar (an Item built by BNetTypes'
// class initialiser, so a constant: not recorded). Not a port of ImplingNode (no catching, no loot).
package content.global.skill.hunter.bnet;
import core.game.node.item.Item;
public class ImplingNode {
 private final Item reward;
 public ImplingNode(Item reward){this.reward=reward;}
 public Item getReward(){return reward;}
}
