package core.game.node.entity;

import core.game.node.Node;
import core.game.node.entity.combat.CombatPulse;
import core.game.node.entity.combat.ImpactHandler;
import core.game.node.entity.impl.PulseManager;
import core.game.node.entity.skill.Skills;
import core.game.world.map.Location;
import core.game.world.update.flag.context.Animation;
import core.game.world.update.flag.context.Graphics;
import java.util.HashMap;
import java.util.Map;
import oracle.W;

/** Adapter: the entity members the package reaches; the changes are recorded under the entity's handle. */
public abstract class Entity extends Node {
    public String handle;
    public boolean active;
    public Object session;
    public final Map<String, Object> attributes = new HashMap<>();
    public final Properties properties = new Properties();
    public final WalkingQueue walking = new WalkingQueue();
    public final Locks locks = new Locks();
    public final ImpactHandler impacts = new ImpactHandler(this);
    public final PulseManager pulses = new PulseManager(this);
    public Skills skills;

    public final class Properties {
        public final CombatPulse combat = new CombatPulse(Entity.this);
        public Animation attackAnimation = Animation.create(0), deathAnimation = Animation.create(0);
        public int combatLevel;
        public void setTeleportLocation(Location l) { W.emit("teleport", Entity.this, l); location = l; }
        public void setRetaliating(boolean b) { W.emit("retaliating", Entity.this, b); }
        public void setAttackAnimation(Animation a) { W.emit("attackAnimation", Entity.this, a.getId()); attackAnimation = a; }
        public void setDefenceAnimation(Animation a) { W.emit("defenceAnimation", Entity.this, a.getId()); }
        public void setDeathAnimation(Animation a) { W.emit("deathAnimation", Entity.this, a.getId()); deathAnimation = a; }
        public Animation getAttackAnimation() { return attackAnimation; }
        public Animation getDeathAnimation() { return deathAnimation; }
        public CombatPulse getCombatPulse() { return combat; }
        public int getCurrentCombatLevel() { return combatLevel; }
        public void setAutocastSpell(Object spell) { W.emit("autocast", Entity.this, spell.getClass().getSimpleName()); }
    }
    public final class WalkingQueue {
        public void reset() { W.emit("walkReset", Entity.this); }
    }
    public final class Locks {
        public void lockMovement(int ticks) { W.emit("lockMovement", Entity.this, ticks); }
    }

    public Properties getProperties() { return properties; }
    public WalkingQueue getWalkingQueue() { return walking; }
    public Locks getLocks() { return locks; }
    public ImpactHandler getImpactHandler() { return impacts; }
    public PulseManager getPulseManager() { return pulses; }
    public Skills getSkills() { return skills; }
    @Override public boolean isActive() { return active; }
    public Location getCenterLocation() { return location; }
    public void setLocation(Location l) { W.emit("setLocation", this, l); location = l; }
    public void lock(int ticks) { W.emit("lock", this, ticks); }
    public boolean animate(Animation a) { W.emit("animate", this, a.getId()); return true; }
    public boolean graphics(Graphics g) { W.emit("graphics", this, g.getId()); return true; }
    public boolean visualize(Animation a, Graphics g) { W.emit("visualize", this, a.getId(), g.getId()); return true; }
    public void faceLocation(Location l) { W.emit("faceLocation", this, l); }
    public void faceTemporary(Entity e, int ticks) { W.emit("faceTemporary", this, e, ticks); }
    public boolean inCombat() { return Boolean.TRUE.equals(attributes.get("@inCombat")); }

    @SuppressWarnings("unchecked")
    public <T> T getExtension(Class<?> clazz) { return (T) session; }
    public void addExtension(Class<?> clazz, Object o) { W.emit("addExtension", this, o); session = o; }
    public void removeExtension(Class<?> clazz) { W.emit("removeExtension", this); session = null; }
    @SuppressWarnings("unchecked")
    public <T> T getAttribute(String key, T fail) {
        Object v = attributes.get(key);
        return v == null ? fail : (T) v;
    }
    public void setAttribute(String key, Object value) { W.emit("setAttribute", this, key, value); attributes.put(key, value); }
    public void removeAttribute(String key) { W.emit("removeAttribute", this, key); attributes.remove(key); }
}
