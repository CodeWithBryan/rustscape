package core.game.world.map;

import core.game.node.Node;
import core.game.node.entity.player.Player;

/** Adapter: getSpawnLocation is a service input, the case's "spawn" (null for none). */
public final class RegionManager {
    public static Location getSpawnLocation(Player owner, Node node) {
        oracle.W.emit("spawn_location", owner == null ? null : owner.tag, node == null ? null : node.tag);
        Object at = oracle.W.state.get("spawn");
        return at == null ? null : oracle.W.toLoc(at);
    }

    private RegionManager() {}
}
