package core.game.system.timer

import org.json.simple.JSONObject
import core.game.node.entity.Entity

/** PersistTimer's save/parse hooks (IncubatorTimer overrides both). */
abstract class PersistTimer(runInterval: Int, identifier: String, isSoft: Boolean = false, isAuto: Boolean = false, flags: Array<TimerFlag> = arrayOf()) : RSTimer(runInterval, identifier, isSoft, isAuto, flags) {
    open fun save(root: JSONObject, entity: Entity) {}
    open fun parse(root: JSONObject, entity: Entity) {}
}
