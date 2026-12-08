package oracle;
import core.game.activity.ActivityPlugin;
import core.game.activity.CutscenePlugin;
import core.game.node.entity.player.Player;
/** The cutscene the case's "inCutscene" puts in the player's "in-cutscene" attribute: only its stop is reached. */
public final class Cutscene extends CutscenePlugin {
    public Cutscene() { super("fluffy cutscene"); }
    @Override public ActivityPlugin newInstance(Player p) { return this; }
}
