package content.global.skill.summoning.familiar;
import core.game.node.entity.player.Player;
import oracle.W;
/** A beast of burden: openInterface is recorded. */
public class BurdenBeast extends Familiar {
    public BurdenBeast(String key, int id) { super(key, id); }
    public BurdenBeast(Player owner, int id) { super(owner, id); }
    public void openInterface() { W.emit("openInterface", "@" + key); }
}
