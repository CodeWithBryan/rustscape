package core.game.activity;
import core.game.node.entity.npc.NPC;
import core.game.node.entity.player.Player;
import core.game.world.map.Location;
import java.util.ArrayList;
import java.util.List;
/**
 * Adapter: the constructor's name and fade, the protected npcs list and getNPCS (the original's); start, end and
 * stop(fade) are recorded (activities-oracle covers their bodies); start answers the case's "starts" (absent: true);
 * open and fade are CutscenePlugin's empty bodies.
 */
public abstract class CutscenePlugin extends ActivityPlugin {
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
    public void fade() {}
    public void end() { oracle.W.emit("cutsceneEnd", oracle.W.label(this)); }
    public Location getStartLocation() { return getBase(); }
    public void stop(boolean fade) { oracle.W.emit("cutsceneStop", oracle.W.label(this), fade); }
    public List<NPC> getNPCS() { return npcs; }
}
