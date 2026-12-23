// The quest kit's Properties: the content kit's getCurrentCombatLevel (recorded as "combatLevel", answered from the
// case's `combatLevel`, default 3) plus setTeleportLocation, recorded as "teleportLocation" with the destination,
// getCombatPulse (unrecorded) whose attack(node) and stop() are recorded as "combatAttack" (the victim: ["npc", oid]
// for an NPC, else its class's simple name) and "combatStop" (PriestInPerilOptionPlugin's dog), and the combat members
// WizardTowerPlugin's wizard NPC compiles against (not modelled: each fails if a case reaches it). Not a port of
// Properties.
package core.game.node.entity.impl;
import oracle.Rec;import java.util.Arrays;
public class Properties {
 public static final class CombatPulse{final int oid;CombatPulse(int oid){this.oid=oid;}
  public void setStyle(core.game.node.entity.combat.CombatStyle style){throw new IllegalStateException("CombatPulse.setStyle is not modelled by the kit");}
  public void attack(core.game.node.Node victim){Rec.emit("combatAttack",oid,victim instanceof core.game.node.entity.npc.NPC?Arrays.asList("npc",((core.game.node.entity.npc.NPC)victim).oid):victim==null?null:victim.getClass().getSimpleName());}
  public void stop(){Rec.emit("combatStop",oid);}}
 final int oid;public Properties(int oid){this.oid=oid;}
 public int getCurrentCombatLevel(){Rec.emit("combatLevel",oid);return oracle.Oracle.worldInt("combatLevel",3);}
 public void setTeleportLocation(core.game.world.map.Location l){Rec.emit("teleportLocation",oid,l==null?null:Arrays.asList(l.x,l.y,l.z));}
 public CombatPulse getCombatPulse(){return new CombatPulse(oid);}
 public void setAutocastSpell(core.game.node.entity.combat.spell.CombatSpell spell){throw new IllegalStateException("Properties.setAutocastSpell is not modelled by the kit");}
}
