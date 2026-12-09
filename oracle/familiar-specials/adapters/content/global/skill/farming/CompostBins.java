package content.global.skill.farming;
import core.game.node.entity.player.Player;
import core.game.node.scenery.Scenery;
import oracle.W;
// CompostBins.forObject(scenery) and getBinForPlayer(player): recorded, a bin when the case declares one ("bin").
public final class CompostBins {
    public static CompostBins forObject(Scenery scenery) { W.emit("compost_bins", W.key(scenery)); return W.state.get("bin") == null ? null : new CompostBins(); }
    public CompostBin getBinForPlayer(Player player) { W.emit("bin_for", W.key(player)); return new CompostBin(); }
}
