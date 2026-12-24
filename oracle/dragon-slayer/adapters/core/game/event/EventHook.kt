package core.game.event
import core.game.node.entity.Entity
/** Adapter: an event hook. */
interface EventHook<T : Event> {
    fun process(entity: Entity, event: T)
}
