// The quest kit's Node: the dialogue-dsl stand-in plus getLocation, which the quest content's option handlers read
// (WizardTowerPlugin.handle), getId, which listener content reads of a used node (PriestInPerilUseListener's
// `used.id`) and DragonSlayer's event hooks of the spell's target, and getName, which those hooks read of the hooked
// entity; each kind answers them itself. A node with no location, id or name of its own fails: no case reaches them.
package core.game.node;
public abstract class Node {
 public core.game.node.entity.npc.NPC asNpc(){return null;}
 public int getId(){throw new IllegalStateException("Node.getId: this stand-in has no id");}
 public String getName(){throw new IllegalStateException("Node.getName: this stand-in has no name");}
 public core.game.world.map.Location getLocation(){throw new IllegalStateException("Node.getLocation: this stand-in has no location");}
}
