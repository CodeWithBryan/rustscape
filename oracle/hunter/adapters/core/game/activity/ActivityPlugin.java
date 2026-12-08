package core.game.activity;
import core.game.node.entity.Entity;
import core.game.node.entity.player.Player;
import core.game.world.map.Location;
import core.game.world.map.zone.MapZone;
import core.game.world.map.zone.ZoneRestriction;
import core.plugin.Plugin;
import oracle.W;
/**
 * Adapter: ActivityPlugin's fields and the members FalconryActivityPlugin calls. start keeps the player as the
 * original does; enter and leave (the spawn location, safe zone and "activity" attribute of the original's bodies)
 * are recorded, not ported.
 */
public abstract class ActivityPlugin extends MapZone implements Plugin<Player> {
    private boolean instanced;
    protected Player player;
    public ActivityPlugin(String name, boolean instanced, boolean multicombat, boolean safe, ZoneRestriction... restrictions) {
        super(name, true, ZoneRestriction.RANDOM_EVENTS);
        this.instanced = instanced;
    }
    public boolean start(Player player, boolean login, Object... args) { this.player = player; return true; }
    @Override public boolean enter(Entity e) { W.emit("activityEnter", W.label(e), getName()); return super.enter(e); }
    @Override public boolean leave(Entity e, boolean logout) { W.emit("activityLeave", W.label(e), getName(), logout); return super.leave(e, logout); }
    public void register() {}
    @Override public Object fireEvent(String identifier, Object... args) { return null; }
    @Override public abstract ActivityPlugin newInstance(Player p) throws Throwable;
    public abstract Location getSpawnLocation();
    public boolean isInstanced() { return instanced; }
    public Player getPlayer() { return player; }
}
