package content.region.kandarin.gnomestronghold.dialogue

// Adapter: GnomeRestaurantPulse's `System.currentTimeMillis()` (a same-package declaration wins over the
// default java.lang import) is the case's "now", recorded.
object System {
    fun currentTimeMillis(): Long = oracle.W.now()
}
