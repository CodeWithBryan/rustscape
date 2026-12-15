package core.game.dialogue

/** Adapter: the Topic constructor the furnace uses. */
open class Topic<T> @JvmOverloads constructor(val text: String, val toStage: T, val skipPlayer: Boolean = false)
