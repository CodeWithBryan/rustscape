// Replaces the dialogue-dsl Node stand-in for listener ports (oracle/content-kit/listener.py): the original Node's
// casts (asNpc, asPlayer, asScenery, asItem: a ClassCastException for another kind, unrecorded), and getId,
// getLocation and getName, which each kind answers itself (recorded there); a kind without its own answer fails the case loudly.
package core.game.node;
public abstract class Node {
 public core.game.node.entity.npc.NPC asNpc(){return (core.game.node.entity.npc.NPC)this;}
 public core.game.node.entity.player.Player asPlayer(){return (core.game.node.entity.player.Player)this;}
 public core.game.node.scenery.Scenery asScenery(){return (core.game.node.scenery.Scenery)this;}
 public core.game.node.item.Item asItem(){return (core.game.node.item.Item)this;}
 public int getId(){throw new AssertionError("the listener kit has no getId for "+getClass().getSimpleName());}
 public core.game.world.map.Location getLocation(){throw new AssertionError("the listener kit has no getLocation for "+getClass().getSimpleName());}
 public String getName(){throw new AssertionError("the listener kit has no getName for "+getClass().getSimpleName());}
}
