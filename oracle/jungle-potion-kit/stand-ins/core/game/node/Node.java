// The Jungle Potion builds' Node: the quest kit's (oracle/quest-kit/stand-ins/core/game/node/Node.java: getId,
// getName and getLocation, which each kind answers itself) with the original Node's casts the listeners call
// (asNpc, asPlayer, asScenery, asItem: a ClassCastException for another kind, unrecorded), as the listener kit's
// Node and the Horror from the Deep builds' have them.
package core.game.node;
public abstract class Node {
 public core.game.node.entity.npc.NPC asNpc(){return (core.game.node.entity.npc.NPC)this;}
 public core.game.node.entity.player.Player asPlayer(){return (core.game.node.entity.player.Player)this;}
 public core.game.node.scenery.Scenery asScenery(){return (core.game.node.scenery.Scenery)this;}
 public core.game.node.item.Item asItem(){return (core.game.node.item.Item)this;}
 public int getId(){throw new IllegalStateException("Node.getId: this stand-in has no id");}
 public String getName(){throw new IllegalStateException("Node.getName: this stand-in has no name");}
 public core.game.world.map.Location getLocation(){throw new IllegalStateException("Node.getLocation: this stand-in has no location");}
}
