// Adapter: PersistTimer's constructor and its open save/parse (core/game/system/timer/PersistTimer.kt). Not a port.
package core.game.system.timer

import core.game.node.entity.Entity
import org.json.simple.JSONObject

abstract class PersistTimer(runInterval: Int, identifier: String, isSoft: Boolean = false, isAuto: Boolean = false) : RSTimer(runInterval, identifier, isSoft, isAuto) {
    open fun save(root: JSONObject, entity: Entity) {}
    open fun parse(root: JSONObject, entity: Entity) {}
}
