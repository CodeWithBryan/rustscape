package core.game.world.map;

import core.game.node.entity.player.Player;
import java.util.ArrayList;
import java.util.List;
import oracle.W;

/** Adapter: forId; getLocalPlayers is the declared list, recorded. */
public final class RegionManager {
    public static Region forId(int id) {
        return new Region(id);
    }

    public static List<Player> getLocalPlayers(Location l) {
        List<Player> out = new ArrayList<>();
        for (String n : W.local("players")) out.add(W.players.computeIfAbsent(n, Player::new));
        W.emit("getLocalPlayers", W.loc(l));
        return out;
    }
}
