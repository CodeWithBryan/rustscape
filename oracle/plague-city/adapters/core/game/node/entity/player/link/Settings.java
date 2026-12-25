package core.game.node.entity.player.link;

import oracle.W;

/** Adapter: the run setting ("run"), recorded. Not a port. */
public class Settings {
    private boolean run = W.flag("run");
    public boolean isRunToggled() { W.emit("isRunToggled"); return run; }
    public void toggleRun() { W.emit("toggleRun"); run = !run; }
}
