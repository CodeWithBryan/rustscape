// The player's essence pouches (PouchManager.kt): repair() and repair(targetPouchId) answer the case's "pouchRepair"
// (whether a pouch needed repair); repair(targetPouchId) records the id. A port reaches it through its own Player
// overlay's pouchManager field.
package content.global.skill.runecrafting;
import oracle.Rec;
public final class PouchManager {
 public boolean repair(){Rec.emit("pouchManager.repair");return oracle.Oracle.worldFlag("pouchRepair");}
 public boolean repair(Integer targetPouchId){Rec.emit("pouchManager.repair",targetPouchId);return oracle.Oracle.worldFlag("pouchRepair");}
}
