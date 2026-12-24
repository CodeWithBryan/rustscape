// Stand-in for Discord.sendToOpenRSC (DragonSlayer's event hooks and WormbrainDialogue), recorded as
// "discordOpenRSC" with the player name and the alert; the original returns at once while DISCORD_OPENRSC_HOOK is
// empty, its default.
package core.integrations.discord
import oracle.Rec
class Discord {
    companion object {
        @JvmStatic fun sendToOpenRSC(player: String, type: String) { Rec.emit("discordOpenRSC", player, type) }
    }
}
