package core.game.system.timer

/** Adapter: the original's constructor shape. */
abstract class PersistTimer(runInterval: Int, identifier: String, isSoft: Boolean = false, isAuto: Boolean = false) : RSTimer(runInterval, identifier, isSoft, isAuto)
