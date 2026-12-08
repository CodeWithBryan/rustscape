// A copy of oracle/quest-kit/stand-ins/core/game/node/entity/impl/Properties.java (a port has one overlay folder): keep the two alike.
// The quest kit's Properties: the content kit's getCurrentCombatLevel (recorded as "combatLevel", answered from the
// case's `combatLevel`, default 3) plus setTeleportLocation, recorded as "teleportLocation" with the destination,
// and the combat members WizardTowerPlugin's wizard NPC compiles against (not modelled: each fails if a case
// reaches it). Not a port of Properties.
package core.game.node.entity.impl;
import oracle.Rec;import java.util.Arrays;
public class Properties {
 public static final class CombatPulse{public void setStyle(core.game.node.entity.combat.CombatStyle style){throw new IllegalStateException("CombatPulse.setStyle is not modelled by the kit");}}
 final int oid;public Properties(int oid){this.oid=oid;}
 public int getCurrentCombatLevel(){Rec.emit("combatLevel",oid);return oracle.Oracle.worldInt("combatLevel",3);}
 public void setTeleportLocation(core.game.world.map.Location l){Rec.emit("teleportLocation",oid,l==null?null:Arrays.asList(l.x,l.y,l.z));}
 public CombatPulse getCombatPulse(){throw new IllegalStateException("Properties.getCombatPulse is not modelled by the kit");}
 public void setAutocastSpell(core.game.node.entity.combat.spell.CombatSpell spell){throw new IllegalStateException("Properties.setAutocastSpell is not modelled by the kit");}
}
