// The Restless Ghost's copy of the quest kit's Properties (CombatPulse.setStyle recorded as "combatStyle" with the
// style's name). The quest kit's Properties: the content kit's getCurrentCombatLevel (recorded as "combatLevel", answered from the
// case's `combatLevel`, default 3) plus getSpawnLocation (recorded "spawnLocation": a static NPC's location) and setTeleportLocation, recorded as "teleportLocation" with the destination,
// getCombatPulse (unrecorded) whose attack(node) and stop() are recorded as "combatAttack" (the victim: ["npc", oid]
// for an NPC, else its class's simple name) and "combatStop" (PriestInPerilOptionPlugin's dog), and the combat members
// WizardTowerPlugin's wizard NPC compiles against (not modelled: each fails if a case reaches it). Not a port of
// Properties.
package core.game.node.entity.impl;
import oracle.Rec;import java.util.Arrays;
public class Properties {
 public static final class CombatPulse{final int oid;CombatPulse(int oid){this.oid=oid;}
  public void setStyle(core.game.node.entity.combat.CombatStyle style){Rec.emit("combatStyle",oid,style==null?null:style.name());}
  public void attack(core.game.node.Node victim){Rec.emit("combatAttack",oid,victim instanceof core.game.node.entity.npc.NPC?Arrays.asList("npc",((core.game.node.entity.npc.NPC)victim).oid):victim==null?null:victim.getClass().getSimpleName());}
  public void stop(){Rec.emit("combatStop",oid);}}
 final int oid;final core.game.world.map.Location spawn;public Properties(int oid){this(oid,null);}
 public Properties(int oid,core.game.world.map.Location spawn){this.oid=oid;this.spawn=spawn;}
 /** getSpawnLocation(): recorded "spawnLocation"; the static NPC's (NPC(id, location)), else null. */
 public core.game.world.map.Location getSpawnLocation(){Rec.emit("spawnLocation",oid);return spawn;}
 public int getCurrentCombatLevel(){Rec.emit("combatLevel",oid);return oracle.Oracle.worldInt("combatLevel",3);}
 /** Compile-only getter (Kotlin's `properties.teleportLocation = ...` needs one): not modelled, fails if reached. */
 public core.game.world.map.Location getTeleportLocation(){throw new IllegalStateException("Properties.getTeleportLocation is not modelled by the kit");}
 public void setTeleportLocation(core.game.world.map.Location l){Rec.emit("teleportLocation",oid,l==null?null:Arrays.asList(l.x,l.y,l.z));}
 public CombatPulse getCombatPulse(){return new CombatPulse(oid);}
 public void setAutocastSpell(core.game.node.entity.combat.spell.CombatSpell spell){throw new IllegalStateException("Properties.setAutocastSpell is not modelled by the kit");}
}
