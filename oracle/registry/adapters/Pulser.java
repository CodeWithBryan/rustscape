package core.game.world;
import core.auth.UserAccountInfo;
import core.game.system.task.Pulse;
import java.util.ArrayList;
import java.util.HashSet;
import java.util.List;
import java.util.Set;
/** GameWorld.getPulser() for the oracle: keeps submitted pulses. */
public final class Pulser {
    public final List<Pulse> submitted = new ArrayList<Pulse>();
    public void submit(Pulse pulse) { submitted.add(pulse); }
}
