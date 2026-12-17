package core.game.node.entity.impl;

import core.game.interaction.MovementPulse;
import core.game.node.entity.Entity;
import core.game.system.task.Pulse;
import oracle.W;

/** Adapter: run records a movement pulse (its destination and path finder) and marks a pulse running; clear unmarks it. */
public final class PulseManager {
    private final Entity entity;
    public boolean running;
    public PulseManager(Entity entity) { this.entity = entity; }
    public void run(Pulse pulse, PulseType type) {
        MovementPulse m = (MovementPulse) pulse;
        W.emit("move", entity, m.destination, m.smart);
        running = true;
    }
    public void clear() { W.emit("clearPulses", entity); running = false; }
    public boolean hasPulseRunning() { return running; }
    public static void cancelDeathTask(Entity e) { W.emit("cancelDeathTask", e); }
}
