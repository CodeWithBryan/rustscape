// ContentAPI's sendDialogueLines and the item and attribute helpers Plague City's dialogues call
// (core/api/ContentAPI.kt), as original text: sendDialogueLines sends through the player's DialogueInterpreter (the
// unchanged class), so what it sends is recorded as the interpreter's calls. A file of its own, so only the ports
// that call it list it in their provenance. sendNPCDialogue, sendItemDialogue, sendDialogue and sendPlayerDialogue
// are the quest kit overlay's (oracle/quest-kit/stand-ins/core/api/ContentAPI.kt).
package core.api

import core.game.node.entity.Entity
import core.game.node.entity.player.Player
import core.game.node.item.Item

/* ORIGINAL_METHOD core/api/ContentAPI.kt :: fun sendDialogueLines(player: Player, vararg message: String) { */

/* ORIGINAL_METHOD core/api/ContentAPI.kt :: fun inEquipmentOrInventory(player: Player, id: Int, amount: Int = 1): Boolean { */

/* ORIGINAL_METHOD core/api/ContentAPI.kt :: fun removeAttributes(entity: Entity, vararg attributes: String) { */
