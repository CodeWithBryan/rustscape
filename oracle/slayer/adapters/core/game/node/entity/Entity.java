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
}
