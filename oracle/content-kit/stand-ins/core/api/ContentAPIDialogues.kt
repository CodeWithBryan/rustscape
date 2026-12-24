// ContentAPI's dialogue senders and the few item and attribute helpers Plague City's dialogues call
// (core/api/ContentAPI.kt), as original text: each sends through the player's DialogueInterpreter (the unchanged
// class), so what they send is recorded as the interpreter's calls. A file of its own, so only the ports that call
// it list it in their provenance. sendNPCDialogue is the quest kit overlay's (oracle/quest-kit/stand-ins).
package core.api

import core.game.node.entity.Entity
import core.game.node.entity.player.Player
import core.game.node.item.Item

/* ORIGINAL_METHOD core/api/ContentAPI.kt :: fun sendItemDialogue(player: Player, item: Any, message: String) { */

/* ORIGINAL_METHOD core/api/ContentAPI.kt :: fun sendDialogue(player: Player, message: String) { */

/* ORIGINAL_METHOD core/api/ContentAPI.kt :: fun sendDialogueLines(player: Player, vararg message: String) { */

/* ORIGINAL_METHOD core/api/ContentAPI.kt :: fun sendPlayerDialogue(player: Player, msg: String, expr: core.game.dialogue.FacialExpression = core.game.dialogue.FacialExpression.NEUTRAL, hide: Boolean = false) { */

/* ORIGINAL_METHOD core/api/ContentAPI.kt :: fun inEquipmentOrInventory(player: Player, id: Int, amount: Int = 1): Boolean { */

/* ORIGINAL_METHOD core/api/ContentAPI.kt :: fun removeAttributes(entity: Entity, vararg attributes: String) { */
