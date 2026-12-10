package core.game.world

import oracle.W

/** Adapter: the settings, read from the case ("perks" absent: no settings). */
class GameSettings(var skillcape_perks: Boolean)

object GameWorld {
    @JvmStatic
    val settings: GameSettings?
        get() {
            W.emit("settings")
            val perks = W.state["perks"] ?: return null
            return GameSettings(perks as Boolean)
        }
}
