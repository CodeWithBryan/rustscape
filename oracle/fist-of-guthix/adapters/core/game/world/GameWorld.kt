package core.game.world

/** Adapter: GameWorld.settings, whose allow_token_purchase the case declares ("allowTokens"). */
object GameWorld {
    var settings: GameSettings? = null
}

class GameSettings(var allow_token_purchase: Boolean)
