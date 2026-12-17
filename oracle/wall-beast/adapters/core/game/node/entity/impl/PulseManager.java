package core.game.node.entity.impl;

import core.game.system.task.Pulse;

/** The pulse manager's current pulse, as declared. */
public class PulseManager {
    public Pulse current;
    public Pulse getCurrent() { return current; }
}
