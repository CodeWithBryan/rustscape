package core.game.system.timer;
/** Adapter: PersistTimer's constructor (its save and parse are the timer registry's, not covered). */
public abstract class PersistTimer extends RSTimer {
    public PersistTimer(int runInterval, String identifier) { super(runInterval, identifier); }
}
