package content.global.skill.farming;
import core.game.node.entity.player.Player;
import core.game.node.scenery.Scenery;
import oracle.W;
// FarmingPatch.forObject(scenery) and getPatchFor(player, addPatch): recorded, answered from the case ("patch").
// getType is compiled for GiantEntNPC.modifyFarmingReward only (never run by the driver).
public final class FarmingPatch {
    public PatchType getType() { throw new UnsupportedOperationException(); }
    public static FarmingPatch forObject(Scenery scenery) { W.emit("farming_patch", W.key(scenery)); return W.flag("patch") ? new FarmingPatch() : null; }
    public Patch getPatchFor(Player player, boolean addPatch) { W.emit("patch_for", W.key(player), addPatch); return new Patch(); }
}
