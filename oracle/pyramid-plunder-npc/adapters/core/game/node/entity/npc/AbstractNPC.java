package core.game.node.entity.npc;

import core.game.interaction.MovementPulse;
import core.game.node.entity.Entity;
import core.game.node.entity.combat.CombatStyle;
import core.game.node.entity.impl.PulseType;
import core.game.node.entity.player.Player;
import core.game.world.map.Location;
import core.plugin.Plugin;
import oracle.W;

/** Adapter: the NPC members PyramidPlunderNPC reaches, recorded or answered from the case's "npc" state. */
public abstract class AbstractNPC extends Entity implements Plugin<Object> {
    /** NPC.dialoguePlayer (public here so the driver can declare it). */
    public Player dialoguePlayer;

    public AbstractNPC(int id, Location location) {
        this.tag = "npc";
        this.location = location;
        W.emit("new_npc", id, W.loc(location));
    }

    public void init() {
        W.emit("init_super", tag, W.loc(location));
    }

    public void clear() {
        W.emit("clear", tag);
    }

    public void handleTickActions() {
        W.emit("super_tick", tag);
    }

    public boolean isAttackable(Entity entity, CombatStyle style, boolean message) {
        W.emit("super_attackable", tag, entity.tag, style == null ? null : style.name(), message);
        return W.flag("npc", "attackable");
    }

    public void onRegionInactivity() {
        W.emit("super_region_inactivity", tag);
    }

    public boolean isIgnoreMultiBoundaries(Entity victim) {
        W.emit("super_ignore_multi", tag);
        return false;
    }

    public abstract AbstractNPC construct(int id, Location location, Object... objects);

    public abstract int[] getIds();

    @Override
    public Plugin<Object> newInstance(Object arg) throws Throwable {
        return this;
    }

    @Override
    public Object fireEvent(String identifier, Object... args) {
        return null;
    }

    public Player getDialoguePlayer() {
        return dialoguePlayer;
    }

    public void setRespawn(boolean respawn) {
        W.emit("set_respawn", tag, respawn);
    }

    public void face(Entity entity) {
        W.emit("face", tag, entity == null ? null : entity.tag);
    }

    public void sendChat(String text) {
        W.emit("chat", tag, text);
    }

    public Locks getLocks() {
        return new Locks();
    }

    public PulseManager getPulseManager() {
        return new PulseManager();
    }

    public Properties getProperties() {
        return new Properties();
    }

    public final class Locks {
        public boolean isMovementLocked() {
            return W.flag("npc", "locked");
        }
    }

    public final class PulseManager {
        public boolean hasPulseRunning() {
            return W.flag("npc", "pulse");
        }

        public void run(MovementPulse pulse, PulseType type) {
            W.emit("follow", pulse.mover.tag, pulse.destination.tag, pulse.finder.name, type.name(), pulse.pulse());
        }
    }

    public final class Properties {
        public CombatPulse getCombatPulse() {
            return new CombatPulse();
        }
    }

    public final class CombatPulse {
        public void attack(Entity victim) {
            W.emit("combat_attack", tag, victim.tag);
        }

        public boolean isAttacking() {
            return W.flag("npc", "attacking");
        }
    }
}
