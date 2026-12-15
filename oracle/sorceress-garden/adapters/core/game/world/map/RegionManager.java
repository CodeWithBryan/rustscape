package core.game.world.map;
import core.game.node.entity.player.Player;
import java.util.ArrayList;
import java.util.List;
import oracle.W;
import org.json.simple.JSONArray;
/** Adapter: getLocalPlayers(location), recorded and answered with the case's declared "local" player indices. */
public final class RegionManager {
    public static List<Player> getLocalPlayers(Location l) {
        W.emit("localPlayers", W.loc(l));
        List<Player> out = new ArrayList<>();
        JSONArray local = (JSONArray) W.state.get("local");
        if (local != null) for (Object i : local) out.add(W.players.get(((Number) i).intValue()));
        return out;
    }
}
