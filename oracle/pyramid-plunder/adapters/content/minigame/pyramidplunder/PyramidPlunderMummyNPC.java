package content.minigame.pyramidplunder;
import core.game.node.Node;
import core.game.node.entity.player.Player;
import core.game.world.map.Location;
import oracle.W;
/**
 * Adapter: the constructor, setRespawn, init and attack the minigame calls, recorded (the NPC class itself,
 * PyramidPlunderNPC's following, chat and combat, is not in this corpus).
 */
public final class PyramidPlunderMummyNPC {
    private boolean respawn = true;
    public PyramidPlunderMummyNPC(Location location, Player player) {
        W.emit("mummy", player.index, W.loc(location));
    }
    public boolean isRespawn() { return respawn; }
    public void setRespawn(boolean respawn) {
        W.emit("mummyRespawn", respawn);
        this.respawn = respawn;
    }
    public void init() { W.emit("mummyInit"); }
    public void attack(Node node) { W.emit("mummyAttack", ((Player) node).index); }
}
