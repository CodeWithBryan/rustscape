package core.game.activity;

import core.game.interaction.Option;
import core.game.node.Node;
import core.game.node.entity.Entity;
import core.game.node.entity.player.Player;
import core.game.world.map.Location;
import core.game.world.map.zone.MapZone;
import core.game.world.map.zone.ZoneRestriction;
import core.plugin.Plugin;
import oracle.W;

/** Adapter: ActivityPlugin's shape; the defaults the package calls through super (leave, death) are recorded. */
public abstract class ActivityPlugin extends MapZone implements Plugin<Player> {
    private final boolean instanced;
    protected Location safeRespawn;
    public ActivityPlugin(String name, boolean instanced, boolean multicombat, boolean safe, ZoneRestriction... restrictions) {
        super(name, true, restrictions);
        this.instanced = instanced;
    }
    public boolean start(Player player, boolean login, Object... args) { return true; }
    public void register() { }
    public boolean isInstanced() { return instanced; }
    @Override public boolean leave(Entity e, boolean logout) { W.emit("superLeave", getName(), e, logout); return true; }
    @Override public boolean death(Entity e, Entity killer) { W.emit("superDeath", getName(), e); return false; }
    @Override public boolean interact(Entity e, Node target, Option option) { return false; }
    @Override public Object fireEvent(String identifier, Object... args) { return null; }
    @Override public abstract ActivityPlugin newInstance(Player p) throws Throwable;
    public abstract Location getSpawnLocation();
}
