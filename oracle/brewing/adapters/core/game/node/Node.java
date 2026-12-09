// Shell of Node: an id and asScenery.
package core.game.node;
public abstract class Node {
 public abstract int getId();
 public core.game.node.scenery.Scenery asScenery(){return (core.game.node.scenery.Scenery)this;}
}
