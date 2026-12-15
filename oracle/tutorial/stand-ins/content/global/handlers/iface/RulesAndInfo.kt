// Recording stand-in for RulesAndInfo.openFor(player) (the rules interface the magic instructor opens when the rules
// are enabled): recorded "rulesAndInfo".
package content.global.handlers.iface
import core.game.node.entity.player.Player
object RulesAndInfo {
    fun openFor(player: Player) { oracle.Rec.emit("rulesAndInfo", player.oid) }
}
