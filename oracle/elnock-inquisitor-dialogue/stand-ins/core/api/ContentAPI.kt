// The dialogue-dsl ContentAPI stand-in (its original members inserted through the kit's markers, as
// oracle/zamorak-mage-dialogue's copy does) plus the content kit's setVarp, setVarbit and getStatLevel.
package core.api

import core.game.dialogue.DialogueFile
import core.game.dialogue.SkillDialogueHandler
import core.game.node.Node
import core.game.node.entity.Entity
import core.game.node.entity.player.Player
import core.game.node.entity.player.link.IronmanMode
import core.game.node.item.Item
import core.game.world.map.Location
import core.tools.Log
import kotlin.math.max
import kotlin.math.min
import oracle.Rec

/* ORIGINAL_METHOD core/api/ContentAPI.kt :: fun face(entity: Entity, toFace: Node, duration: Int = -1) { */

/* ORIGINAL_METHOD core/api/ContentAPI.kt :: fun openDialogue(player: Player, dialogue: Any, vararg args: Any) { */

/* ORIGINAL_METHOD core/api/ContentAPI.kt :: fun sendInputDialogue(player: Player, numeric: Boolean, prompt: String, handler: (value: Any) -> Unit) { */

/* ORIGINAL_METHOD core/api/ContentAPI.kt :: fun sendInputDialogue(player: Player, type: InputType, prompt: String, handler: (value: Any) -> Unit) { */

/* ORIGINAL_METHOD core/api/ContentAPI.kt :: enum class SecondaryBankAccountActivationResult { */

fun log(origin: Class<*>, type: Log, message: String) { Rec.emit("log", origin.simpleName, type.name, Rec.units(message)) }
fun sendMessage(player: Player, message: String) { Rec.emit("apiMessage", player.oid, Rec.units(message)) }
fun removeItem(player: Player, item: Item): Boolean { Rec.emit("removeItem", player.oid, item.ref); return oracle.Oracle.flag("remove") }
fun hasSealOfPassage(player: Player): Boolean { Rec.emit("seal", player.oid); return oracle.Oracle.flag("seal") }
fun hasIronmanRestriction(player: Player, restriction: IronmanMode): Boolean { Rec.emit("ironman", player.oid, restriction.name); return oracle.Oracle.flag("uim") }
fun hasAwaitingGrandExchangeCollections(player: Player): Boolean { Rec.emit("geAwaiting", player.oid); return oracle.Oracle.flag("ge") }
fun openBankAccount(player: Player) { Rec.emit("openBank", player.oid) }
fun openBankPinSettings(player: Player) { Rec.emit("pinSettings", player.oid) }
fun openGrandExchangeCollectionBox(player: Player) { Rec.emit("collectionBox", player.oid) }
fun activateSecondaryBankAccount(player: Player): SecondaryBankAccountActivationResult { Rec.emit("activate", player.oid); return SecondaryBankAccountActivationResult.valueOf(oracle.Oracle.text("activation")) }
fun hasActivatedSecondaryBankAccount(player: Player): Boolean { Rec.emit("activated", player.oid); return oracle.Oracle.flag("activated") }
fun isUsingSecondaryBankAccount(player: Player): Boolean { Rec.emit("usingSecondary", player.oid); return oracle.Oracle.flag("secondary") }
fun toggleBankAccount(player: Player) { Rec.emit("toggleBank", player.oid); oracle.Oracle.toggle("secondary") }

/* ORIGINAL_LINE core/api/ContentAPI.kt :: private class ContentAPI */

// setVarp, setVarbit and getStatLevel: the content kit's (oracle/content-kit/stand-ins/core/api/ContentAPIShared.kt,
// recorded and answered alike), here because the Java original reaches them through ContentAPIKt: this overlay's
// ContentAPIShared.kt replaces the kit's with nothing.
@JvmOverloads
fun setVarp(player: Player, varpIndex: Int, value: Int, save: Boolean = false) { Rec.emit("setVarp", player.oid, varpIndex, value, save); oracle.Oracle.setKitVar("varps", varpIndex, value) }
@JvmOverloads
fun setVarbit(player: Player, varbitId: Int, value: Int, save: Boolean = false) { Rec.emit("setVarbit", player.oid, varbitId, value, save); oracle.Oracle.setKitVar("varbits", varbitId, value) }
fun getStatLevel(entity: Entity, skill: Int): Int { Rec.emit("statLevel", skill); return core.game.node.entity.skill.Skills.level("levels", skill) }
