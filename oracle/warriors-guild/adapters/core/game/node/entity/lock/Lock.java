package core.game.node.entity.lock;
import oracle.W;
/** Adapter: the message; unlock recorded with the player it was set on. */
public final class Lock {
    public final String message;
    public int owner = -1;
    public Lock(String message) { this.message = message; }
    public void lock() {}
    public void unlock() { W.emit("unlockEquipmentLock", (long) owner); }
}
