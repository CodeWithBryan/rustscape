package core.api
import core.game.event.PickUpEvent
import core.game.event.SpellCastEvent
/** Adapter: the two event classes DragonSlayer hooks. */
object Event {
    @JvmStatic val SpellCast = SpellCastEvent::class.java
    @JvmStatic val PickedUp = PickUpEvent::class.java
}
