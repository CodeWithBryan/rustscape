package core.game.system.timer;
import oracle.W;
/** Adapter: a timer the case's `timers` list names is present. */
public final class TimerManager {
    public Object getTimer(String name) {
        W.emit("getTimer", name);
        org.json.simple.JSONArray timers = (org.json.simple.JSONArray) W.state.get("timers");
        return timers != null && timers.contains(name) ? name : null;
    }
}
