package core.game.world;
import core.game.system.task.Pulse;
// submit is recorded with the pulse's label.
public class PulseRunner {
    public void submit(Pulse pulse) { oracle.W.emit("submit", oracle.W.keep(pulse)); }
}
