// Stand-in for WeaponInterface: a Component (the original's interface id is the weapon's; here 0), built with the
// player and recorded "newWeaponInterface". Not a port.
package core.game.node.entity.combat.equipment;
import oracle.Rec;
public class WeaponInterface extends core.game.component.Component {
 public WeaponInterface(core.game.node.entity.player.Player player){super(0);Rec.emit("newWeaponInterface",player.oid);}
}
