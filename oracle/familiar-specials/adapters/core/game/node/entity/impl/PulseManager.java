package core.game.node.entity.impl;
import oracle.W;
// getPulseManager().clear(): recorded.
public final class PulseManager {
    private final String key;
    public PulseManager(String key) { this.key = key; }
    public void clear() { W.emit("clear_pulses", key); }
}
