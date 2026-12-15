// Replaces the dialogue-dsl core.api.Event (DialogueClosed only) with the members TutorialStage hooks: each the
// original's class literal (core/api/Event.kt), over the event classes of this oracle's TutorialEvents.kt.
package core.api

import core.game.event.*

object Event {
    @JvmStatic val ResourceProduced = ResourceProducedEvent::class.java
    @JvmStatic val NPCKilled = NPCKillEvent::class.java
    @JvmStatic val FireLit = LitFireEvent::class.java
    @JvmStatic val Interacted = InteractionEvent::class.java
    @JvmStatic val ButtonClicked = ButtonClickEvent::class.java
    @JvmStatic val DialogueClosed = DialogueCloseEvent::class.java
    @JvmStatic val UsedWith = UseWithEvent::class.java
}
