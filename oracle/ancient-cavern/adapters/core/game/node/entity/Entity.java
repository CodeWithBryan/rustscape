package core.game.node.entity;

import core.game.node.Node;
import core.game.node.entity.combat.ImpactHandler;
import core.game.node.entity.impl.Animator;
import core.game.world.map.Location;
import oracle.W;

/** Adapter: an entity labelled for the trace; its locks, attributes, impact handler, properties and animator are
 * recorded or answered from the case's "attrs". */
public class Entity extends Node {
    public final String name;

    public Entity(String name, int id, Location location) {
        super(id, location);
        this.name = name;
    }

    public Animator getAnimator() {
        return new Animator(name);
    }

    public void lock(int ticks) {
        W.emit("entity_lock", name, ticks);
    }

    public void unlock() {
        W.emit("entity_unlock", name);
    }

    public ImpactHandler getImpactHandler() {
        return new ImpactHandler(name);
    }

    public Properties getProperties() {
        return new Properties();
    }

    @SuppressWarnings("unchecked")
    public <T> T getAttribute(String key, T def) {
        return W.attr(name, key, def);
    }

    public void setAttribute(String key, Object value) {
        W.setAttr(name, key, value);
    }

    public void removeAttribute(String key) {
        W.removeAttr(name, key);
    }

    public final class Properties {
        public void setTeleportLocation(Location l) {
            W.emit("teleport", name, W.loc(l));
        }

        public CombatPulse getCombatPulse() {
            return new CombatPulse();
        }
    }

    public final class CombatPulse {
        public void attack(Node victim) {
            W.emit("combat_attack", name, ((Entity) victim).name);
        }
    }
}
