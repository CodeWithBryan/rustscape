package core.game.world.map;

import core.game.node.entity.player.Player;
import java.util.List;

/** Adapter: a chunk's players. */
public final class RegionChunk {
    private final List<Player> players;
    public RegionChunk(List<Player> players) { this.players = players; }
    public List<Player> getPlayers() { return players; }
}
