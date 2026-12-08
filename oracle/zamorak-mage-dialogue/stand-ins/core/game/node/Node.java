// A copy of oracle/quest-kit/stand-ins/core/game/node/Node.java (a port has one overlay folder): keep the two alike.
// The quest kit's Node: the dialogue-dsl stand-in plus getLocation, which the quest content's option handlers read
// (WizardTowerPlugin.handle). A node with no location of its own (an NPC here) fails: no case reaches it.
package core.game.node;
public abstract class Node {
 public core.game.node.entity.npc.NPC asNpc(){return null;}
 public core.game.world.map.Location getLocation(){throw new IllegalStateException("Node.getLocation: this stand-in has no location");}
}
