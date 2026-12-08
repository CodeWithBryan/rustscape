// The player's essence pouches (PouchManager.kt): repair() answers the case's "pouchRepair" (whether a pouch
// needed repair). A port reaches it through its own Player overlay's pouchManager field.
package content.global.skill.runecrafting;
import oracle.Rec;
public final class PouchManager {
 public boolean repair(){Rec.emit("pouchManager.repair");return oracle.Oracle.worldFlag("pouchRepair");}
}
