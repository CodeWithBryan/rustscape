package core.game.node.entity;
import core.game.node.Node;
import core.game.system.task.Pulse;
import oracle.W;
/** Adapter: the pulse manager. */
public abstract class Entity extends Node {
    private final PulseManager pulses = new PulseManager();
    public PulseManager getPulseManager() { return pulses; }
    // Compile-only (FluffyCutscene and FluffyDialogue): each throws.
    public void face(Entity entity) { throw new UnsupportedOperationException("not modelled"); }
    public void faceLocation(core.game.world.map.Location location) { throw new UnsupportedOperationException("not modelled"); }
    public void faceTemporary(Entity entity, int ticks) { throw new UnsupportedOperationException("not modelled"); }
    public void sendChat(String message) { throw new UnsupportedOperationException("not modelled"); }
    public boolean graphics(core.game.world.update.flag.context.Graphics graphics) { throw new UnsupportedOperationException("not modelled"); }
    public void clear() { throw new UnsupportedOperationException("not modelled"); }
    /** Adapter: run records the pulse and keeps it for the driver. */
    public static final class PulseManager {
        public void run(Pulse pulse) { W.run(pulse); }
    }
}
