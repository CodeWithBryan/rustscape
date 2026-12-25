package core.game.activity;
import core.game.node.entity.npc.NPC;
import core.game.node.entity.player.Player;
import core.game.system.task.Pulse;
import core.game.world.map.Location;
import java.util.ArrayList;
import java.util.List;
/**
 * Adapter: the constructor's name and fade, the protected npcs list, getNPCS, getMapState and getRemovedTabs (the
 * original's bodies and TABS); start, end and stop(fade) are recorded (activities-oracle covers their bodies);
 * start answers the case's "starts" (absent: true).
 */
public abstract class CutscenePlugin extends ActivityPlugin {
    private static final int[] TABS = new int[] { 0, 1, 2, 3, 4, 5, 6, 11, 12 };
    private final boolean fade;
    protected final List<NPC> npcs = new ArrayList<>(20);
    public CutscenePlugin(String name) { this(name, true); }
    public CutscenePlugin(String name, boolean fade) { super(name); this.fade = fade; }
    public boolean isFade() { return fade; }
    public boolean start(Player player, boolean login, Object... args) {
        oracle.W.emit("cutsceneStart", oracle.W.label(this), oracle.W.label(player), login, args.length);
        return !Boolean.FALSE.equals(oracle.W.state.get("starts"));
    }
    public void open() {}
    public void end() { oracle.W.emit("cutsceneEnd", oracle.W.label(this)); }
    public Location getStartLocation() { return getBase(); }
    public void stop(boolean fade) { oracle.W.emit("cutsceneStop", oracle.W.label(this), fade); }
    public Pulse getStartPulse() { throw new UnsupportedOperationException("not modelled"); }
    public List<NPC> getNPCS() { return npcs; }
    public int getMapState() { return 2; }
    public int[] getRemovedTabs() { return TABS; }
}
