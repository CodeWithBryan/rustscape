package core.game.world

import oracle.W

/** Adapter: the settings' dev flag and the tick count are the case's declared `dev` and `worldTicks`. */
object GameWorld {
    class Settings(val isDevMode: Boolean)
    @JvmStatic val settings: Settings? get() = Settings(W.flag("dev"))
    @JvmStatic val ticks: Int get() = W.number("worldTicks", 0)
}
