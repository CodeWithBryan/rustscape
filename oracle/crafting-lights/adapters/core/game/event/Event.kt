package core.game.event

/** Adapter: the marker interface of Events.kt and the one event these sources dispatch, as pinned there. */
interface Event
data class LitLightSourceEvent(val litLightSourceId: Int) : Event
