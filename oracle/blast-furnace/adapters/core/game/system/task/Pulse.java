package core.game.system.task;

import core.game.node.Node;

/** Adapter: the Pulse members the furnace overrides; the driver calls pulse() and stop(). */
public abstract class Pulse {
    private boolean running = true;

    public Pulse() {}

    public Pulse(int delay) {}

    public Pulse(int delay, Node... checks) {}

    public abstract boolean pulse();

    public void stop() {
        running = false;
    }

    public boolean isRunning() {
        return running;
    }
}
