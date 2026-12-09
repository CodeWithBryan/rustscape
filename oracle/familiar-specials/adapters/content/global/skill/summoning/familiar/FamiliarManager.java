package content.global.skill.summoning.familiar;
import oracle.W;
// player.getFamiliarManager().isOwner(familiar): recorded; true for the owner unless the case declares notOwner
// (the framework's body, with its "This is not your familiar." message, is world/familiars').
public final class FamiliarManager {
    private final core.game.node.entity.player.Player player;
    public FamiliarManager(core.game.node.entity.player.Player player) { this.player = player; }
    public boolean isOwner(Familiar familiar) {
        W.emit("is_owner", player.key, W.key(familiar));
        return "p".equals(player.key) && !W.flag("notOwner");
    }
    public Familiar getFamiliar() { return W.flag("noFamiliar") ? null : (Familiar) W.nodes.get("f"); }
}
