// Recording stand-in for Properties: getCurrentCombatLevel() answered from the case's world `combatLevel`
// (default 3). Not a port of Properties.
package core.game.node.entity.impl;
import oracle.Rec;
public class Properties {
 final int oid;public Properties(int oid){this.oid=oid;}
 public int getCurrentCombatLevel(){Rec.emit("combatLevel",oid);return oracle.Oracle.worldInt("combatLevel",3);}
}
