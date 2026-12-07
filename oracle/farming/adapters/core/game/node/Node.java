package core.game.node;

import core.game.world.map.Location;

/** Adapter: the casts and the location the farming handlers ask of a node. */
public abstract class Node {
    public abstract int getId();
    public Location getLocation() { return new Location(); }
    public core.game.node.item.Item asItem() { return (core.game.node.item.Item) this; }
    public core.game.node.entity.npc.NPC asNpc() { return (core.game.node.entity.npc.NPC) this; }
    public core.game.node.scenery.Scenery asScenery() { return (core.game.node.scenery.Scenery) this; }
}
