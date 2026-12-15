package core.game.activity;

import core.game.node.entity.player.Player;
import core.game.world.map.Location;
import core.game.world.map.zone.MapZone;
import core.game.world.map.zone.ZoneRestriction;
import core.plugin.Plugin;

/** Adapter: ActivityPlugin's shape (its zone members are MapZone's adapter; register() is empty, as the original's). */
public abstract class ActivityPlugin extends MapZone implements Plugin<Player> {
    private final boolean instanced;
    public ActivityPlugin(String name, boolean instanced, boolean multicombat, boolean safe, ZoneRestriction... restrictions) {
        super(name, true, ZoneRestriction.RANDOM_EVENTS);
        this.instanced = instanced;
    }
    public boolean start(Player player, boolean login, Object... args) { return true; }
    public void register() { }
    public boolean isInstanced() { return instanced; }
    @Override public Object fireEvent(String identifier, Object... args) { return null; }
    @Override public abstract ActivityPlugin newInstance(Player p) throws Throwable;
    public abstract Location getSpawnLocation();
}
