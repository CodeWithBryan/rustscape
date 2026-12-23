// The quest kit's Node: the dialogue-dsl stand-in plus getLocation, which the quest content's option handlers read
// (WizardTowerPlugin.handle), and getId, which listener content reads of a used node (PriestInPerilUseListener's
// `used.id`) and each kind answers itself. A node with no location or id of its own fails: no case reaches it.
package core.game.node;
public abstract class Node {
 public core.game.node.entity.npc.NPC asNpc(){return null;}
 public core.game.world.map.Location getLocation(){throw new IllegalStateException("Node.getLocation: this stand-in has no location");}
 public int getId(){throw new IllegalStateException("Node.getId: this stand-in has no id");}
}
