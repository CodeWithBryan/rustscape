package content.minigame.bountyhunter;
import core.game.node.entity.player.Player;
import java.util.HashMap;
import java.util.Map;
import org.json.simple.JSONObject;
/** Adapter: the case's activity ("bounty": {"entry": false} for no entry, or the target's tile, null for none). */
public final class BountyHunterActivity {
    final Map<Player, BountyEntry> players = new HashMap<>();
    public BountyHunterActivity(JSONObject spec) {
        if (!Boolean.FALSE.equals(spec.get("entry"))) players.put(oracle.Oracle.player(), new BountyEntry(spec.get("target")));
    }
}
