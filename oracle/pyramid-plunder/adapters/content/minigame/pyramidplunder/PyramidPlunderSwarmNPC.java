package content.minigame.pyramidplunder;
import core.game.node.Node;
import core.game.node.entity.player.Player;
import core.game.world.map.Location;
import oracle.W;
/**
 * Adapter: the constructor, setRespawn, init and attack the minigame calls, recorded (the NPC class itself,
 * PyramidPlunderNPC's following, chat and combat, is not in this corpus).
 */
public final class PyramidPlunderSwarmNPC {
    private boolean respawn = true;
    public PyramidPlunderSwarmNPC(Location location, Player player) {
        W.emit("swarm", player.index, W.loc(location));
    }
    public boolean isRespawn() { return respawn; }
    public void setRespawn(boolean respawn) {
        W.emit("swarmRespawn", respawn);
        this.respawn = respawn;
    }
    public void init() { W.emit("swarmInit"); }
    public void attack(Node node) { W.emit("swarmAttack", ((Player) node).index); }
}
