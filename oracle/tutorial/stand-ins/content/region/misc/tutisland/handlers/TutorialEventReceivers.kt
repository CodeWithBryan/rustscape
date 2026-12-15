// Stand-ins for the full tutorial's event receivers (TutorialEventReceivers.kt, not ported): the objects TutorialStage
// hooks and the magic instructor unhooks, each an EventHook that is never fired here.
package content.region.misc.tutisland.handlers

import core.game.event.*
import core.game.node.entity.Entity

object TutorialButtonReceiver : EventHook<ButtonClickEvent> { override fun process(entity: Entity, event: ButtonClickEvent) {} }
object TutorialInteractionReceiver : EventHook<InteractionEvent> { override fun process(entity: Entity, event: InteractionEvent) {} }
object TutorialResourceReceiver : EventHook<ResourceProducedEvent> { override fun process(entity: Entity, event: ResourceProducedEvent) {} }
object TutorialUseWithReceiver : EventHook<UseWithEvent> { override fun process(entity: Entity, event: UseWithEvent) {} }
object TutorialFireReceiver : EventHook<LitFireEvent> { override fun process(entity: Entity, event: LitFireEvent) {} }
object TutorialKillReceiver : EventHook<NPCKillEvent> { override fun process(entity: Entity, event: NPCKillEvent) {} }
