package content.global.skill.summoning.familiar;
import core.game.node.entity.npc.NPC;
import core.game.node.entity.player.Player;
import oracle.W;
/** A declared familiar: its owner; startFollowing is recorded. */
public class Familiar extends NPC {
    public Player owner;
    public Familiar(String key, int id) { super(key, id); }
    public Player getOwner() { return owner; }
    public void startFollowing() { W.emit("startFollowing", "@" + key); }
}
