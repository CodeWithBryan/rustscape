package core.game.node.entity;

import core.game.node.entity.combat.CombatStyle;
import core.game.world.map.Location;
import core.game.world.update.flag.context.Animation;
import core.game.world.update.flag.context.Graphics;
import oracle.W;

/** Adapter: the Entity members the arena classes reach; every effect records itself under the entity's name. */
public abstract class Entity extends core.game.node.Node {
    public final String name;
    protected Entity(String name, int id, Location location) { super(id, location); this.name = name; }
    public void setLocation(Location l) { W.emit("setLocation", name, W.loc(l)); location = l; }
    public void lock() { W.emit("lock", name); }
    public void lock(int ticks) { W.emit("lockFor", name, ticks); }
    public void unlock() { W.emit("unlock", name); }
    public boolean animate(Animation a) { W.emit("animate", name, a.getId()); return true; }
    public boolean visualize(Animation a, Graphics g) { W.emit("visualize", name, a.getId(), g.getId(), g.getHeight()); return true; }
    public void teleport(Location l, int ticks) { W.emit("teleportDelayed", name, W.loc(l), ticks); }
    public void fullRestore() { W.emit("fullRestore", name); }
    public boolean faceTemporary(Entity e, int ticks) { W.emit("faceTemporary", name, e.name, ticks); return true; }
    public boolean sendChat(String text) { W.emit("chat", name, text); return true; }
    public void startDeath(Entity killer) { W.emit("startDeath", name, killer == null ? null : killer.name); }
    public void init() { W.emit("init", name); }
    public void clear() { W.emit("clear", name); }
    public void handleTickActions() { W.emit("tick", name); }
    public boolean isActive() { return true; }

    public final Animator animator = new Animator();
    public Animator getAnimator() { return animator; }
    public final Properties properties = new Properties();
    public Properties getProperties() { return properties; }
    private final Manager pulses = new Manager();
    public Manager getPulseManager() { return pulses; }
    private final Queue queue = new Queue();
    public Queue getWalkingQueue() { return queue; }
    private final Impacts impacts = new Impacts();
    public Impacts getImpactHandler() { return impacts; }

    public final class Animator {
        public void reset() { W.emit("animatorReset", name); }
        public boolean forceAnimation(Animation a) { W.emit("forceAnimation", name, a.getId()); return true; }
    }
    public final class Manager {
        public void clear() { W.emit("pulseClear", name); }
    }
    public final class Queue {
        public void reset() { W.emit("walkReset", name); }
    }
    public final class Impacts {
        public void setDisabledTicks(int ticks) { W.emit("disabledTicks", name, ticks); }
    }
    public final class Properties {
        private final Combat combat = new Combat();
        public void setTeleportLocation(Location l) { W.emit("teleport", name, W.loc(l)); }
        public Combat getCombatPulse() { return combat; }
        public void setSpell(core.game.node.entity.combat.spell.CombatSpell s) { W.emit("spell", name, s.id); }
        public void setAutocastSpell(core.game.node.entity.combat.spell.CombatSpell s) { W.emit("autocast", name, s.id); }
        /** The death animation of the NPC's definition: 836 declared. */
        public Animation getDeathAnimation() { return new Animation(836); }
    }
    public final class Combat {
        public void attack(core.game.node.Node victim) { W.emit("attack", name, ((Entity) victim).name); }
        public boolean isAttacking() { return W.flag(name, "attacking"); }
        public boolean isInCombat() { return W.flag(name, "inCombat"); }
        public void setStyle(CombatStyle style) { W.emit("style", name, style.name()); }
    }
}
