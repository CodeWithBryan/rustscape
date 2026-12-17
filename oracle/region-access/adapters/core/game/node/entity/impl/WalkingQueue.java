package core.game.node.entity.impl;
/** Adapter: reset and addPath recorded (the walk is the walking port's). */
public final class WalkingQueue {
    public void reset() { oracle.W.emit("walkReset"); }
    public void addPath(int x, int y) { oracle.W.emit("addPath", x, y); }
}
