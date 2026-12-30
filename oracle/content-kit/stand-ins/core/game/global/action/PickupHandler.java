// Stand-in for PickupHandler (core.game.global.action, a Kotlin object): ShieldArravPlugin's crossbow take calls
// PickupHandler.take(player, (GroundItem) node). Compile-only: the kit's item options pass an Item, whose cast fails
// before the call. Not a port.
package core.game.global.action;
public final class PickupHandler {
 private PickupHandler(){}
 public static boolean take(core.game.node.entity.player.Player player,core.game.node.item.GroundItem item){throw new UnsupportedOperationException("PickupHandler.take");}
}
