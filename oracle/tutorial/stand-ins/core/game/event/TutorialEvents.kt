// The event classes TutorialStage hooks besides DialogueCloseEvent (core/game/event/Events.kt, which is not compiled
// here): empty classes of the original names (a hook is recorded by the class's simple name). No event is raised.
package core.game.event

class ResourceProducedEvent : Event
class NPCKillEvent : Event
class LitFireEvent : Event
class InteractionEvent : Event
class ButtonClickEvent : Event
class UseWithEvent : Event
