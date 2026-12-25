package core.integrations.discord
import oracle.W
/** Adapter: Discord.sendToOpenRSC, recorded. */
class Discord {
    companion object {
        @JvmStatic fun sendToOpenRSC(player: String, type: String) { W.emit("discord", player, type) }
    }
}
