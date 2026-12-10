package core.game.node.entity;
import core.game.node.Node;
import core.game.node.entity.combat.ImpactHandler;
import core.game.node.entity.impl.Properties;
import core.game.node.entity.skill.Skills;
import core.game.world.update.flag.context.Animation;
import oracle.W;
/** Adapter: the members the slayer bodies reach. */
public abstract class Entity extends Node {
    private final Properties properties = new Properties();
    private final ImpactHandler impactHandler = new ImpactHandler();
    public Properties getProperties() { return properties; }
    public ImpactHandler getImpactHandler() { return impactHandler; }
    public abstract Skills getSkills();
    public boolean animate(Animation animation) { W.emit("animate", animation.getId(), animation.getPriority().name()); return true; }
    /** The player at (3200, 3200, 0), every NPC at (3205, 3200, 0). */
    public String who() { return this instanceof core.game.node.entity.player.Player ? "player" : "npc"; }
    public core.game.world.map.Location getLocation() {
        W.emit("location", who());
        return "player".equals(who()) ? new core.game.world.map.Location(3200, 3200, 0) : new core.game.world.map.Location(3205, 3200, 0);
    }
    public boolean graphics(core.game.world.update.flag.context.Graphics g) { W.emit("graphics", who(), g.id, g.height, g.delay); return true; }
    public void teleport(core.game.world.map.Location l, int ticks) { W.emit("teleport", who(), l.x, l.y, l.z, ticks); }
}
